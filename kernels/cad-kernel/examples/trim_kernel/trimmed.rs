//! Common Bernstein coordinates on a trimmed parameter rectangle.
//! See TrimmedSpline.lean. No sampling or inversion of a Vandermonde matrix.
use std::slice;
const MAX: usize = 18;

// Rows of the blossom map for [a,b]. All arguments are in one span.
// Degree elevation then compares nets of different degrees cell by cell.
pub(super) fn extract(
    t: &[f64],
    p: usize,
    q: usize,
    a: f64,
    b: f64,
    extend: bool,
    out: &mut [f64],
) -> Option<usize> {
    // STEP rounding can put a terminal knot a few ulps away from
    // the source. Restrict the endpoint polynomial on the requested
    // interval directly, without dividing by that tiny common span.
    let last = t.len() - p - 2;
    if !a.is_finite() || !b.is_finite() || a >= b {
        return None;
    }
    let s = if extend && a < t[p] && t[0] == t[p] {
        p
    } else if extend && a >= t[last + 1] && t[last + 1] == t[t.len() - 1] {
        last
    } else {
        t.partition_point(|x| *x <= a).checked_sub(1)?
    };
    if s < p || s > last || b > t[s + 1] {
        if !(extend && s == last && t[last + 1] == t[t.len() - 1]) {
            return None;
        }
    }
    let n = p + 1;
    for r in 0..=p {
        let row = &mut out[r * n..(r + 1) * n];
        row.fill(0.);
        row[p] = 1.;
        for h in (1..=p).rev() {
            let x = if h <= p - r { a } else { b };
            for j in h..=p {
                let l = t[s - p + j];
                let u = t[s + j + 1 - h];
                let w = (x - l) / (u - l);
                if !w.is_finite() || (!extend && !(0. ..=1.).contains(&w)) {
                    return None;
                }
                row[j - 1] += (1. - w) * row[j];
                row[j] *= w;
            }
        }
    }
    for d in p + 1..=q {
        for j in (1..=d).rev() {
            let w = j as f64 / d as f64;
            for i in 0..n {
                let k = j * n + i;
                out[k] = if j == d {
                    out[k - n]
                } else {
                    w * out[k - n] + (1. - w) * out[k]
                };
            }
        }
    }
    Some(s - p)
}

// Caller supplies m+1 breakpoints, n knots, m first columns and
// m*(q+1)*(p+1) contiguous writable coefficients in disjoint storage.
#[no_mangle]
unsafe extern "C" fn trim_blossom(
    n: usize,
    p: usize,
    q: usize,
    m: usize,
    knots: *const f64,
    breaks: *const f64,
    first: *mut usize,
    weights: *mut f64,
) -> bool {
    unsafe { blossom(n, p, q, m, knots, breaks, first, weights, false) }
}

#[no_mangle]
unsafe extern "C" fn trim_blossom_extended(
    n: usize,
    p: usize,
    q: usize,
    m: usize,
    knots: *const f64,
    breaks: *const f64,
    first: *mut usize,
    weights: *mut f64,
) -> bool {
    unsafe { blossom(n, p, q, m, knots, breaks, first, weights, true) }
}

unsafe fn blossom(
    n: usize,
    p: usize,
    q: usize,
    m: usize,
    knots: *const f64,
    breaks: *const f64,
    first: *mut usize,
    weights: *mut f64,
    extend: bool,
) -> bool {
    if !(1..=MAX).contains(&p) || q < p || q > MAX || n < 2 * p + 2 || m == 0 {
        return false;
    }
    let t = unsafe { slice::from_raw_parts(knots, n) };
    let b = unsafe { slice::from_raw_parts(breaks, m + 1) };
    if t.windows(2).any(|a| !(a[0] <= a[1])) {
        return false;
    }
    let columns = unsafe { slice::from_raw_parts_mut(first, m) };
    let rows = (q + 1) * (p + 1);
    let out = unsafe { slice::from_raw_parts_mut(weights, m * rows) };
    for j in 0..m {
        let Some(k) = extract(
            t,
            p,
            q,
            b[j],
            b[j + 1],
            extend,
            &mut out[j * rows..(j + 1) * rows],
        ) else {
            return false;
        };
        columns[j] = k;
    }
    true
}

// Per-cell coordinate bound. A nonfinite active coefficient must always
// defeat the acceptance test, even next to a discarded cell.
#[no_mangle]
unsafe extern "C" fn trim_coeff_error(
    n: usize,
    m: usize,
    p: usize,
    q: usize,
    reference: *const [f64; 3],
    candidate: *const [f64; 3],
    mask: *const u8,
    errors: *mut f64,
) {
    let len = n * m * p * q;
    let a = unsafe { slice::from_raw_parts(reference, len) };
    let b = unsafe { slice::from_raw_parts(candidate, len) };
    let active = unsafe { slice::from_raw_parts(mask, n * m) };
    let out = unsafe { slice::from_raw_parts_mut(errors, n * m) };
    out.fill(0.);
    for i in 0..n * p {
        for j in 0..m {
            let cell = i / p * m + j;
            if active[cell] == 0 {
                continue;
            }
            let start = (i * m + j) * q;
            let mut e = out[cell];
            for k in start..start + q {
                for c in 0..3 {
                    let d = (a[k][c] - b[k][c]).abs();
                    e = if d.is_finite() {
                        e.max(d)
                    } else {
                        f64::INFINITY
                    };
                }
            }
            out[cell] = e;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restrict_then_elevate() {
        let t = [-2., -2., 0., 8., 8.];
        let mut a = [0.; 6];
        assert_eq!(extract(&t, 1, 2, 2., 6., false, &mut a), Some(1));
        assert_eq!(a, [0.75, 0.25, 0.5, 0.5, 0.25, 0.75]);
        assert_eq!(extract(&t, 1, 2, -1., 1., false, &mut a), None);
    }
    #[test]
    fn exterior_uses_terminal_polynomial_only() {
        let t = [0., 0., 1., 2., 2.];
        let mut a = [0.; 4];
        assert_eq!(extract(&t, 1, 1, -0.25, 0., false, &mut a), None);
        assert_eq!(extract(&t, 1, 1, -0.25, 0., true, &mut a), Some(0));
        assert_eq!(a, [1.25, -0.25, 1., 0.]);
        assert_eq!(extract(&t, 1, 1, 2., 2.5, true, &mut a), Some(1));
        assert_eq!(a, [0., 1., -0.5, 1.5]);
        assert_eq!(extract(&t, 1, 1, 0.5, 2.5, true, &mut a), None);
    }
    #[test]
    fn masked_residuals() {
        let a = [[0.; 3]; 4];
        let b = [[1.; 3], [f64::NAN; 3], [0.; 3], [f64::INFINITY; 3]];
        let mut result = [0.; 4];
        unsafe {
            trim_coeff_error(
                2,
                2,
                1,
                1,
                a.as_ptr(),
                b.as_ptr(),
                [1, 0, 1, 1].as_ptr(),
                result.as_mut_ptr(),
            );
        }
        assert_eq!(result, [1., 0., 0., f64::INFINITY]);
    }
}

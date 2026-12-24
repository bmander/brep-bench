//! Continuity obligations at a junction of two polynomial spans.
//! The error model is a box on the extracted Bernstein coefficients,
//! not the less restrictive uniform geometric norm. See AdaptiveSpans.lean.
use std::slice;

fn junction(
    left: &mut [f64],
    right: &mut [f64],
    ratio: [f64; 2],
    tol: [f64; 2],
    scores: &mut [f64],
) {
    // Work from the common endpoint outwards. Reverse the left derivative
    // sign at every level. Scales never exceed one, even for narrow spans.
    let (mut a, mut b) = (1., 1.);
    for (order, score) in scores.iter_mut().enumerate() {
        for j in 0..left.len() - order - 1 {
            left[j] = (left[j] - left[j + 1]) * 0.5;
            right[j] = (right[j + 1] - right[j]) * 0.5;
        }
        a *= ratio[0];
        b *= ratio[1];
        let gap = (a * left[0] - b * right[0]).abs();
        *score = score.max(gap / (a * tol[0] + b * tol[1]));
    }
}

// Caller supplies disjoint arrays. Each of n spans has two half-spans,
// each with k+1 rows of m scalar coefficients. A zero budget marks an
// inactive transverse coordinate. Output has (n-1)*k entries.
#[no_mangle]
unsafe extern "C" fn trim_continuity(
    n: usize,
    m: usize,
    k: usize,
    widths: *const f64,
    coeff: *const f64,
    budget: *const f64,
    out: *mut f64,
) -> bool {
    if n < 2
        || m == 0
        || !(1..=12).contains(&k)
        || n > isize::MAX as usize / 16 / (k + 1) / m
        || widths.is_null()
        || coeff.is_null()
        || budget.is_null()
        || out.is_null()
    {
        return false;
    }
    let h = unsafe { slice::from_raw_parts(widths, n) };
    let c = unsafe { slice::from_raw_parts(coeff, 2 * n * m * (k + 1)) };
    let eps = unsafe { slice::from_raw_parts(budget, 2 * n * m) };
    let dst = unsafe { slice::from_raw_parts_mut(out, (n - 1) * k) };
    if h.iter().any(|x| !x.is_finite() || *x <= 0.) || eps.iter().any(|x| !x.is_finite() || *x < 0.)
    {
        return false;
    }
    let (mut l, mut r) = ([0.; 13], [0.; 13]);
    for i in 1..n {
        let scores = &mut dst[(i - 1) * k..i * k];
        scores.fill(0.);
        let w = h[i - 1].min(h[i]);
        for j in 0..m {
            let e = 2 * i * m + j;
            let tol = [eps[e - m], eps[e]];
            if tol.contains(&0.) {
                continue;
            }
            for v in 0..=k {
                l[v] = c[(2 * i * (k + 1) - 1 - v) * m + j];
                r[v] = c[(2 * i * (k + 1) + v) * m + j];
                if !l[v].is_finite() || !r[v].is_finite() {
                    return false;
                }
            }
            junction(
                &mut l[..=k],
                &mut r[..=k],
                [w / h[i - 1], w / h[i]],
                tol,
                scores,
            );
        }
    }
    dst.iter().all(|v| v.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unequal_width_and_order() {
        let mut s = [0.; 2];
        junction(
            &mut [1., 0., 0.],
            &mut [1., 3., 9.],
            [1., 0.5],
            [0.01, 0.01],
            &mut s,
        );
        assert_eq!(s, [0., 0.]);
        junction(
            &mut [1., 0., 0.],
            &mut [1., 3., 10.],
            [1., 0.5],
            [0.01, 0.01],
            &mut s,
        );
        assert_eq!(s, [0., 5.]);
    }
    #[test]
    fn masked_and_invalid() {
        let mut result = [0.];
        let call = |s: &mut [f64], h: &[f64; 2], eps: &[f64; 4]| unsafe {
            trim_continuity(
                2,
                1,
                1,
                h.as_ptr(),
                [0., 1., 1., 2., 2., 0., 0., 0.].as_ptr(),
                eps.as_ptr(),
                s.as_mut_ptr(),
            )
        };
        assert!(call(&mut result, &[1., 1.], &[1., 1., 0., 1.]));
        assert_eq!(result, [0.]);
        assert!(call(&mut result, &[1., 1.], &[1.; 4]));
        assert_eq!(result, [0.75]);
        assert!(!call(&mut result, &[0., 1.], &[1.; 4]));
    }
}

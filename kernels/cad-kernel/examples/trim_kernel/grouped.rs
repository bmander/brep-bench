//! Banded Givens QR for simultaneous spline row fitting. See GroupedFit.lean.
//! This minimizes a discrete objective only. The caller must check the surface.
use std::slice;

fn rotate(a: &mut [f64], b: &mut [f64], c: f64, s: f64) {
    for (x, y) in a.iter_mut().zip(b) {
        (*x, *y) = (c * *x + s * *y, c * *y - s * *x);
    }
}

fn solve(
    first: &[usize],
    width: usize,
    a: &[f64],
    rhs: &mut [f64],
    cols: usize,
    out: &mut [f64],
) -> bool {
    let n = out.len() / cols;
    if first.windows(2).any(|p| p[0] > p[1])
        || first.last().is_none_or(|&j| j > n - width)
        || !a.iter().chain(rhs.iter()).all(|x| x.is_finite())
    {
        return false;
    }
    let mut r = vec![0_f64; n * width];
    out.fill(0.);
    for ((&start, row), b) in first
        .iter()
        .zip(a.chunks_exact(width))
        .zip(rhs.chunks_exact_mut(cols))
    {
        let mut work = [0.; 13];
        work[..width].copy_from_slice(row);
        // Every earlier row ends at or before start + width. There
        // can be no fill beyond the right edge of the incoming band.
        for j in 0..width {
            let v = work[j];
            if v == 0. {
                continue;
            }
            let i = start + j;
            let top = &mut r[i * width..(i + 1) * width];
            let u = top[0];
            let d = u.hypot(v);
            let (c, s) = (u / d, v / d);
            top[0] = d;
            rotate(&mut top[1..width - j], &mut work[j + 1..width], c, s);
            rotate(&mut out[i * cols..(i + 1) * cols], b, c, s);
        }
    }
    let scale = r.iter().fold(0_f64, |m, x| m.max(x.abs()));
    for i in (0..n).rev() {
        let row = &r[i * width..(i + 1) * width];
        if row[0] <= 64. * f64::EPSILON * scale {
            return false;
        }
        let (b, later) = out[i * cols..].split_at_mut(cols);
        for (&coef, x) in row[1..].iter().zip(later.chunks_exact(cols)) {
            for (v, y) in b.iter_mut().zip(x) {
                *v -= coef * y;
            }
        }
        for x in b {
            *x /= row[0];
        }
    }
    out.iter().chain(rhs.iter()).all(|x| x.is_finite())
}

/// # Safety
/// Aligned, nonoverlapping arrays of lengths m, m*w, m*c and n*c.
/// rhs is workspace. On success it contains the trailing residual rows.
#[no_mangle]
pub unsafe extern "C" fn trim_group_qr(
    m: usize,
    n: usize,
    w: usize,
    c: usize,
    first: *const usize,
    a: *const f64,
    rhs: *mut f64,
    out: *mut f64,
) -> bool {
    if !(1..=13).contains(&w)
        || m < n
        || n < w
        || c == 0
        || m > isize::MAX as usize / 8 / w.max(c)
        || first.is_null()
        || a.is_null()
        || rhs.is_null()
        || out.is_null()
    {
        return false;
    }
    solve(
        slice::from_raw_parts(first, m),
        w,
        slice::from_raw_parts(a, m * w),
        slice::from_raw_parts_mut(rhs, m * c),
        c,
        slice::from_raw_parts_mut(out, n * c),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coupled_rows_and_orthogonal_defect() {
        // Two RHS, one exact and one with a nonzero left-null component.
        let mut b = [1., 2., 3., 2., 2., 3., 6., 6., 4., 4.];
        let mut x = [0.; 6];
        assert!(solve(
            &[0, 0, 0, 1, 1],
            2,
            &[1., 0., 1., 1., 0., 1., 1., 1., 0., 1.],
            &mut b,
            2,
            &mut x
        ));
        for (&v, w) in x.iter().zip([1., 1., 2., 2., 4., 4.]) {
            assert!((v - w).abs() < 1e-13);
        }
        assert!((b.iter().map(|x| x * x).sum::<f64>() - 3.).abs() < 1e-13);
    }
    #[test]
    fn reject_missing_pivot_and_bad_bands() {
        for first in [[0, 0, 0], [1, 0, 1], [0, 1, 2]] {
            assert!(!solve(&first, 2, &[1.; 6], &mut [1.; 3], 1, &mut [0.; 3]));
        }
    }
}

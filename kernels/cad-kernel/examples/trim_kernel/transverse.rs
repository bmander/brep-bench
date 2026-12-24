//! Necessary polynomial approximation tests for a moving section chart.
//! On a single knot span a degree d spline has zero difference of order
//! d + 1. TransverseShear.lean proves the propagated error budget.

use std::slice;

fn defect(points: &[[f64; 3]]) -> f64 {
    let n = points.len();
    let mut work = [[0.; 3]; 14];
    if points.iter().flatten().any(|x| !x.is_finite()) {
        return f64::INFINITY;
    }
    work[..n].copy_from_slice(points);
    for width in (1..n).rev() {
        for i in 0..width {
            for j in 0..3 {
                work[i][j] = (work[i + 1][j] - work[i][j]) * 0.5;
            }
        }
    }
    work[0].iter().map(|x| x.abs()).fold(0., f64::max)
}

// The caller provides disjoint arrays of m*(degree+2) points and m outputs.
#[no_mangle]
unsafe extern "C" fn trim_section_defect(
    degree: usize,
    m: usize,
    points: *const [f64; 3],
    out: *mut f64,
) -> bool {
    if !(1..=12).contains(&degree)
        || m == 0
        || points.is_null()
        || out.is_null()
        || m > isize::MAX as usize / (degree + 2) / 24
    {
        return false;
    }
    let src = unsafe { slice::from_raw_parts(points, m * (degree + 2)) };
    let dst = unsafe { slice::from_raw_parts_mut(out, m) };
    for (p, v) in src.chunks_exact(degree + 2).zip(dst) {
        *v = defect(p);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degree_and_budget() {
        let mut p = vec![[0.; 3]; 9];
        for (i, x) in p.iter_mut().enumerate() {
            x[0] = (i as f64).powi(7);
            x[1] = if i % 2 == 0 { 0.001 } else { -0.001 };
        }
        assert_eq!(defect(&p), 0.001);
        p[1][1] = f64::NAN;
        assert!(defect(&p).is_infinite());
    }
}

// Maximise the total bending reward less penalty * total variation of
// the ridge position. On ordered columns the left and right maxima each
// need just one pass. O(rows * cols), including the traceback.
#[no_mangle]
unsafe extern "C" fn trim_ridge(
    rows: usize,
    cols: usize,
    coords: *const f64,
    score: *const f64,
    penalty: f64,
    path: *mut usize,
) -> bool {
    if rows == 0
        || cols == 0
        || rows > isize::MAX as usize / 8 / cols
        || coords.is_null()
        || score.is_null()
        || path.is_null()
        || !penalty.is_finite()
        || penalty < 0.
    {
        return false;
    }
    let x = unsafe { slice::from_raw_parts(coords, cols) };
    let scores = unsafe { slice::from_raw_parts(score, rows * cols) };
    let out = unsafe { slice::from_raw_parts_mut(path, rows) };
    if x.iter().chain(scores).any(|z| !z.is_finite()) || x.windows(2).any(|z| z[0] >= z[1]) {
        return false;
    }
    let mut prev = scores[..cols].to_vec();
    let mut links = vec![0; rows * cols];
    for i in 1..rows {
        let parent = &mut links[i * cols..(i + 1) * cols];
        parent[0] = 0;
        for j in 1..cols {
            let v = prev[j - 1] - penalty * (x[j] - x[j - 1]);
            if v > prev[j] {
                prev[j] = v;
                parent[j] = parent[j - 1];
            } else {
                parent[j] = j;
            }
        }
        for j in (0..cols - 1).rev() {
            let v = prev[j + 1] - penalty * (x[j + 1] - x[j]);
            if v > prev[j] {
                prev[j] = v;
                parent[j] = parent[j + 1];
            }
        }
        for j in 0..cols {
            prev[j] += scores[i * cols + j];
        }
    }
    let mut best = 0;
    for j in 1..cols {
        if prev[j] > prev[best] {
            best = j;
        }
    }
    for i in (0..rows).rev() {
        out[i] = best;
        best = links[i * cols + best];
    }
    true
}

#[cfg(test)]
mod ridge_tests {
    use super::*;
    #[test]
    fn compare_exhaustive() {
        let x: [f64; 3] = [0., 0.2, 1.];
        let scores = [1., 2., 3., 4., 1., 1., 0., 1., 2.];
        for penalty in [0., 0.3, 1.2, 5., 100.] {
            let mut path = [0; 3];
            assert!(unsafe {
                trim_ridge(
                    3,
                    3,
                    x.as_ptr(),
                    scores.as_ptr(),
                    penalty,
                    path.as_mut_ptr(),
                )
            });
            let value = |[i, j, k]: [usize; 3]| {
                scores[i] + scores[j + 3] + scores[k + 6]
                    - penalty * ((x[i] - x[j]).abs() + (x[j] - x[k]).abs())
            };
            for n in 0..27 {
                assert!(value(path) + 1e-10 >= value([n / 9, n / 3 % 3, n % 3]));
            }
        }
    }
}

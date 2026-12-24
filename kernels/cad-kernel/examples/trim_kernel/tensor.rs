//! Componentwise displacement bounds on common Bernstein rectangles.
//! TensorReduction.lean justifies splitting either axis and testing
//! every child in the same parameter domain. No sample accepts a cell.
use std::slice;
type Point = [f64; 3];
const N: usize = 13;
type Net = [[Point; N]; N];

fn check(p: &Net, m: usize, n: usize, limit: f64, depth: usize) -> f64 {
    let mut worst = 0_f64;
    let mut jump = [0_f64; 2];
    for i in 0..m {
        for j in 0..n {
            for d in 0..3 {
                let x = p[i][j][d];
                if !x.is_finite() {
                    return f64::INFINITY;
                }
                worst = worst.max(x.abs());
                if i > 0 {
                    jump[0] = jump[0].max((x - p[i - 1][j][d]).abs());
                }
                if j > 0 {
                    jump[1] = jump[1].max((x - p[i][j - 1][d]).abs());
                }
            }
        }
    }
    if worst <= limit || depth == 0 {
        return worst;
    }
    // If any corner exceeds the component budget, the current hull
    // is already a sufficient upper bound to reject the candidate.
    for i in [0, m - 1] {
        for j in [0, n - 1] {
            if p[i][j].iter().any(|v| v.abs() > limit) {
                return worst;
            }
        }
    }
    let mut a = [[[0.; 3]; N]; N];
    let mut b = a;
    let transpose = jump[0] > jump[1];
    let (rows, cols) = if transpose { (n, m) } else { (m, n) };
    for i in 0..rows {
        let mut v = [[0.; 3]; N];
        for j in 0..cols {
            v[j] = if transpose { p[j][i] } else { p[i][j] };
        }
        for row in 0..cols {
            let right = cols - 1 - row;
            a[i][row] = v[0];
            b[i][right] = v[right];
            for j in 0..right {
                for d in 0..3 {
                    v[j][d] = 0.5 * v[j][d] + 0.5 * v[j + 1][d];
                }
            }
        }
    }
    let lo = check(&a, rows, cols, limit, depth - 1);
    if lo > limit {
        return worst;
    }
    lo.max(check(&b, rows, cols, limit, depth - 1))
}

// Contiguous source and candidate arrays [nx*m,ny*n,3], one budget
// and result per cell. A zero budget marks a cell outside all trims.
// The caller supplies separate, aligned, fully allocated buffers.
#[no_mangle]
unsafe extern "C" fn trim_tensor_bound(
    nx: usize,
    ny: usize,
    m: usize,
    n: usize,
    depth: usize,
    a: *const Point,
    b: *const Point,
    budgets: *const f64,
    out: *mut f64,
) -> bool {
    if !(2..=N).contains(&m)
        || !(2..=N).contains(&n)
        || depth > 10
        || nx == 0
        || ny == 0
        || nx > 100000000 / ny / m / n
        || a.is_null()
        || b.is_null()
        || budgets.is_null()
        || out.is_null()
    {
        return false;
    }
    let len = nx * ny * m * n;
    let (src, dst, tol, res) = unsafe {
        (
            slice::from_raw_parts(a, len),
            slice::from_raw_parts(b, len),
            slice::from_raw_parts(budgets, nx * ny),
            slice::from_raw_parts_mut(out, nx * ny),
        )
    };
    for h in 0..nx * ny {
        if !tol[h].is_finite() || tol[h] < 0. {
            return false;
        }
        res[h] = 0.;
        if tol[h] == 0. {
            continue;
        }
        let mut net = [[[0.; 3]; N]; N];
        let first = (h / ny * m * ny + h % ny) * n;
        for i in 0..m {
            for j in 0..n {
                let l = first + i * ny * n + j;
                for d in 0..3 {
                    net[i][j][d] = src[l][d] - dst[l][d];
                }
            }
        }
        res[h] = check(&net, m, n, tol[h], depth);
    }
    true
}

#[test]
fn mixed_residual() {
    let mut p = [[[0.; 3]; N]; N];
    p[1][1][0] = 4.;
    assert_eq!(check(&p, 3, 3, 1., 0), 4.);
    // After the first split both axes have equal maximum first differences.
    // The tie rule may choose the same direction once more before transposing.
    assert_eq!(check(&p, 3, 3, 1., 3), 1.);
    assert!(check(&p, 3, 3, 0.99, 8) > 0.99);
    p[0][2][1] = f64::NAN;
    assert!(check(&p, 3, 3, 1., 3).is_infinite());
}

#[test]
fn rectangular_cells_and_mask() {
    // Two rows of three quadratic-by-linear patches, stored as one net.
    let src = [[0.; 3]; 36];
    let mut dst = src;
    dst[4 * 6 + 3][2] = 2.;
    dst[5 * 6][1] = 42.;
    let tol = [1., 1., 1., 0., 1., 1.];
    let mut out = [0.; 6];
    assert!(unsafe {
        trim_tensor_bound(
            2,
            3,
            3,
            2,
            8,
            src.as_ptr(),
            dst.as_ptr(),
            tol.as_ptr(),
            out.as_mut_ptr(),
        )
    });
    assert_eq!(out, [0., 0., 0., 0., 1., 0.]);
}

//! CurveGuard.lean. A trim lies in the box of its Bernstein poles.
//! Restrict the chart residual to the intersection of that box and
//! the unit cell. Subdivide the trim when this enclosure is too loose.
use std::slice;

const N: usize = 13;
type Point = [f64; 3];
type Row = [Point; N];
type Arc = [[f64; 2]; N];

fn cut(mut row: Row, n: usize, lo: f64, hi: f64) -> Row {
    // Left diagonal at hi followed by right diagonal at lo / hi.
    // The collapsed interval at zero needs no division.
    if hi == 0. {
        return [row[0]; N];
    }
    if hi < 1. {
        for i in 1..n {
            for j in (i..n).rev() {
                for d in 0..3 {
                    row[j][d] = (1. - hi) * row[j - 1][d] + hi * row[j][d];
                }
            }
        }
    }
    if lo > 0. {
        let t = lo / hi;
        for i in (1..n).rev() {
            for j in 0..i {
                for d in 0..3 {
                    row[j][d] = (1. - t) * row[j][d] + t * row[j + 1][d];
                }
            }
        }
    }
    row
}

// The input net is indexed [v][u] after restriction. For each
// component subtract the plane matching three corners. The affine
// trend has Bernstein coefficients given by its values on the UV
// control polygon. Sum the two interval enclosures componentwise.
fn correlated(
    rect: &[Row; N],
    m: usize,
    n: usize,
    lo: [f64; 2],
    hi: [f64; 2],
    arc: &[[f64; 2]],
) -> f64 {
    let mut worst = 0_f64;
    for d in 0..3 {
        let c = rect[0][0][d];
        let du = rect[0][m - 1][d] - c;
        let dv = rect[n - 1][0][d] - c;
        let (mut bottom, mut top) = (0_f64, 0_f64);
        for (j, row) in rect[..n].iter().enumerate() {
            for (i, p) in row[..m].iter().enumerate() {
                let v = p[d]
                    - (c + du * (i as f64 / (m - 1) as f64) + dv * (j as f64 / (n - 1) as f64));
                if !v.is_finite() {
                    return f64::INFINITY;
                }
                bottom = bottom.min(v);
                top = top.max(v);
            }
        }
        for p in arc {
            let coord = |i: usize| {
                if hi[i] == lo[i] {
                    0.
                } else {
                    (p[i] - lo[i]) / (hi[i] - lo[i])
                }
            };
            let value = c + du * coord(0) + dv * coord(1);
            if !value.is_finite() {
                return f64::INFINITY;
            }
            worst = worst.max((value + bottom).abs()).max((value + top).abs());
        }
    }
    worst
}

fn bound(
    net: &[Point],
    m: usize,
    n: usize,
    arc: &Arc,
    count: usize,
    tol: f64,
    depth: usize,
) -> f64 {
    let mut lo = [1_f64; 2];
    let mut hi = [0_f64; 2];
    for p in &arc[..count] {
        for d in 0..2 {
            lo[d] = lo[d].min(p[d]);
            hi[d] = hi[d].max(p[d]);
        }
    }
    // Avoid projecting a disjoint hull onto the side of the cell.
    for d in 0..2 {
        if arc[..count].iter().all(|p| p[d] < 0.) || arc[..count].iter().all(|p| p[d] > 1.) {
            return 0.;
        }
        lo[d] = lo[d].max(0.);
        hi[d] = hi[d].min(1.);
    }
    let mut temp = [[[0.; 3]; N]; N];
    for i in 0..m {
        let mut row = [[0.; 3]; N];
        row[..n].copy_from_slice(&net[i * n..(i + 1) * n]);
        let restricted = cut(row, n, lo[1], hi[1]);
        for j in 0..n {
            temp[j][i] = restricted[j];
        }
    }
    let mut rect = [[[0.; 3]; N]; N];
    let mut worst = 0_f64;
    for (j, row) in temp[..n].iter().enumerate() {
        let restricted = cut(*row, m, lo[0], hi[0]);
        rect[j] = restricted;
        for v in restricted[..m].iter().flatten() {
            if !v.is_finite() {
                return f64::INFINITY;
            }
            worst = worst.max(v.abs());
        }
    }
    if worst <= tol || depth == 0 {
        return worst;
    }
    // On a true arc the two coordinates share one parameter. Bound
    // the affine part on that curve and the remainder on its box.
    // Depth zero may be a box-only extrapolation record, so it must
    // never be treated as a diagonal line.
    let affine = correlated(&rect, m, n, lo, hi, &arc[..count]);
    if affine <= tol {
        return affine;
    }
    let mut a = *arc;
    let mut b = *arc;
    for i in 1..count {
        for j in 0..count - i {
            for d in 0..2 {
                b[j][d] = 0.5 * b[j][d] + 0.5 * b[j + 1][d];
            }
        }
        a[i] = b[0];
    }
    let left = bound(net, m, n, &a, count, tol, depth - 1);
    // On rejection return a bound for the whole parent.
    if left > tol {
        return worst;
    }
    left.max(bound(net, m, n, &b, count, tol, depth - 1))
}

/// # Safety
/// Aligned immutable arrays of cells*m*n points, jobs cell indices,
/// jobs polygons of 13 UV pairs and jobs counts. Output is a disjoint
/// writable array of cells scalars. A zero count is a box-only record
/// with its two corners in the first slots. Never bisect such a record.
#[no_mangle]
pub unsafe extern "C" fn trim_curve_guard(
    cells: usize,
    m: usize,
    n: usize,
    jobs: usize,
    tol: f64,
    net: *const Point,
    which: *const usize,
    arcs: *const Arc,
    counts: *const u8,
    out: *mut f64,
) -> bool {
    if !(2..=N).contains(&m)
        || !(2..=N).contains(&n)
        || cells == 0
        || jobs == 0
        || cells > isize::MAX as usize / 24 / m / n
        || jobs > isize::MAX as usize / 16 / N
        || !tol.is_finite()
        || tol <= 0.
        || net.is_null()
        || which.is_null()
        || arcs.is_null()
        || counts.is_null()
        || out.is_null()
    {
        return false;
    }
    let net = slice::from_raw_parts(net, cells * m * n);
    let out = slice::from_raw_parts_mut(out, cells);
    let which = slice::from_raw_parts(which, jobs);
    let counts = slice::from_raw_parts(counts, jobs);
    let arcs = slice::from_raw_parts(arcs, jobs);
    if !net.iter().flatten().all(|x| x.is_finite()) {
        return false;
    }
    out.fill(0.);
    for a in 0..jobs {
        let i = which[a];
        let count = counts[a] as usize;
        if i >= cells
            || count == 1
            || count > N
            || !arcs[a][..count.max(2)]
                .iter()
                .flatten()
                .all(|x| x.is_finite())
        {
            return false;
        }
        if out[i] > tol {
            continue;
        }
        let z = bound(
            &net[i * m * n..(i + 1) * m * n],
            m,
            n,
            &arcs[a],
            count.max(2),
            tol,
            if count == 0 { 0 } else { 14 },
        );
        out[i] = out[i].max(z);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_and_clipped() {
        let mut row = [[0.; 3]; N];
        row[2][0] = 1.;
        let sub = cut(row, 3, 0.25, 0.75);
        assert_eq!([sub[0][0], sub[1][0], sub[2][0]], [0.0625, 0.1875, 0.5625]);
        assert!(cut(row, 3, 0., 0.)[..3].iter().all(|x| x[0] == 0.));
        assert!(cut(row, 3, 0.5, 0.5)[..3].iter().all(|x| x[0] == 0.25));
    }
    #[test]
    fn shared_parameter_cancels_linear_trend() {
        // The whole-box bound is 1. Along v=u the linear part is zero
        // even before bisection. A separate 0.002 mixed term remains.
        let mut arc = [[0.; 2]; N];
        arc[1] = [1., 1.];
        let p = [[0.; 3], [-1.; 3], [1.; 3], [0.002; 3]];
        assert_eq!(bound(&p, 2, 2, &arc, 2, 0.003, 1), 0.002);
        // Box-only records must not benefit from diagonal cancellation.
        assert_eq!(bound(&p, 2, 2, &arc, 2, 0.003, 0), 1.);
        // A clipped line still has meaningful extrapolated trend poles.
        arc[0] = [-1., -1.];
        arc[1] = [2., 2.];
        assert_eq!(bound(&p, 2, 2, &arc, 2, 0.003, 1), 0.002);
    }
    #[test]
    fn diagonal_and_bowed_arc() {
        let mut arc = [[0.; 2]; N];
        arc[0] = [-0.1, -0.1];
        arc[1] = [1.1, 1.1];
        let p = [[0.; 3], [-1.; 3], [1.; 3], [0.; 3]];
        assert!(bound(&p, 2, 2, &arc, 2, 0.01, 10) <= 0.01);
        arc[2] = arc[1];
        arc[1] = [0., 1.];
        assert!(bound(&p, 2, 2, &arc, 3, 0.01, 10) > 0.01);
    }
}

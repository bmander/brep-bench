//! One disjoint sweep of weighted knot eliminations. GridElimination.lean
//! describes the obstruction and a minimax correction in a control box.
//! This is a proposal. A fresh common-cell comparison is mandatory.
use std::slice;
const N: usize = 14;
type P = [f64; 3];

// Eliminate the last copy j. Insertion into the shorter vector would be
// identity outside [lo,hi], with two endpoint copies inside the window.
fn remove(
    t: &[f64],
    k: usize,
    j: usize,
    lo: usize,
    hi: usize,
    p: &[P],
    b: &[f64],
    out: &mut [P],
) -> bool {
    let cols = p.len() / (hi - lo + 1);
    let n = hi - lo;
    let mut a = [0.; N];
    a[0] = 1.;
    for r in 1..n {
        let i = lo + r;
        a[r] = (t[j] - t[i]) / (t[i + k + 1] - t[i]);
        if !(0. < a[r] && a[r] < 1.) {
            return false;
        }
    }
    let mut w = [0.; N];
    w[0] = 1.;
    let mut peak = 0;
    for r in 0..n {
        w[r + 1] = -w[r] * a[r] / (1. - a[r + 1]);
        if !w[r + 1].is_finite() {
            return false;
        }
        if w[r + 1].abs() > w[peak].abs() {
            peak = r + 1;
        }
    }
    let norm = w[peak].abs();
    for x in &mut w[..=n] {
        *x /= norm;
    }
    for c in 0..cols {
        let mut cap = 0.;
        let mut defect = [0.; 3];
        for r in 0..=n {
            let h = r * cols + c;
            cap += w[r].abs() * b[h];
            // The columns of the insertion matrix form a partition of
            // unity. Center before summation to avoid a large offset.
            for d in 0..3 {
                defect[d] += w[r] * (p[h][d] - p[peak * cols + c][d]);
            }
        }
        if !cap.is_finite() || defect.iter().any(|x| !x.is_finite() || x.abs() > cap) {
            return false;
        }
        for d in 0..3 {
            let ratio = if cap == 0. { 0. } else { defect[d] / cap };
            let row = |r: usize| p[r * cols + c][d] - ratio * b[r * cols + c].copysign(w[r]);
            // The equation at the largest cofactor is implied by the
            // others. Solve towards it from both ends.
            for r in 0..peak {
                out[r * cols + c][d] = if r == 0 {
                    row(0)
                } else {
                    (row(r) - (1. - a[r]) * out[(r - 1) * cols + c][d]) / a[r]
                };
            }
            for r in (peak + 1..=n).rev() {
                out[(r - 1) * cols + c][d] = if r == n {
                    row(n)
                } else {
                    (row(r) - a[r] * out[r * cols + c][d]) / (1. - a[r])
                };
            }
            // Validate the actual reconstructed coordinates, including
            // zero budgets, before allowing subsequent eliminations.
            for r in 0..=n {
                let h = r * cols + c;
                let val = if r == 0 {
                    out[c][d]
                } else if r == n {
                    out[h - cols][d]
                } else {
                    (1. - a[r]) * out[h - cols][d] + a[r] * out[h][d]
                };
                if !val.is_finite() || (val - p[h][d]).abs() > b[h] {
                    return false;
                }
            }
        }
    }
    true
}

// Caller owns distinct aligned buffers. Input and output grids are
// [rows,cols,3]. The mask is indexed by original knot-vector index.
#[no_mangle]
unsafe extern "C" fn trim_eliminate(
    rows: usize,
    cols: usize,
    k: usize,
    t: *const f64,
    p: *const P,
    b: *const f64,
    drop: *mut u8,
    out: *mut P,
) -> bool {
    if !(1..=12).contains(&k)
        || rows <= k
        || cols == 0
        || rows > 100000000 / cols
        || t.is_null()
        || p.is_null()
        || b.is_null()
        || drop.is_null()
        || out.is_null()
    {
        return false;
    }
    let m = rows + k + 1;
    let len = rows * cols;
    let (t, p, b, drop, out) = unsafe {
        (
            slice::from_raw_parts(t, m),
            slice::from_raw_parts(p, len),
            slice::from_raw_parts(b, len),
            slice::from_raw_parts_mut(drop, m),
            slice::from_raw_parts_mut(out, len),
        )
    };
    if t.iter().any(|v| !v.is_finite())
        || t.windows(2).any(|a| a[0] > a[1])
        || t[0] != t[k]
        || t[rows] != t[m - 1]
        || t[k] >= t[rows]
        || b.iter().any(|x| !x.is_finite() || *x < 0.)
        || p.iter().flatten().any(|x| !x.is_finite())
    {
        return false;
    }
    drop.fill(0);
    let mut first = k + 1;
    let mut prev = 0;
    let mut removed = 0;
    while first < rows {
        let mut j = first;
        while j + 1 < rows && t[j + 1] == t[first] {
            j += 1;
        }
        if j - first >= k || t[first] <= t[k] || t[j] >= t[rows] {
            return false;
        }
        let lo = j - k - 1;
        let hi = first;
        // Successive proposals share neither a pole nor an insertion
        // stencil, so the unmodified input can be scanned once.
        if lo >= prev {
            let input = lo * cols..(hi + 1) * cols;
            let dst = (lo - removed) * cols..(hi - removed) * cols;
            if remove(t, k, j, lo, hi, &p[input.clone()], &b[input], &mut out[dst]) {
                out[(prev - removed) * cols..(lo - removed) * cols]
                    .copy_from_slice(&p[prev * cols..lo * cols]);
                prev = hi + 1;
                drop[j] = 1;
                removed += 1;
            }
        }
        first = j + 1;
    }
    out[(prev - removed) * cols..(rows - removed) * cols].copy_from_slice(&p[prev * cols..]);
    true
}

// See GridElimination.projected. Bounds are relative to the source support.
fn projected(a: &[[f64; 4]], b: &[[f64; 4]]) -> Option<f64> {
    let mut minimum = f64::INFINITY;
    let mut gap = [0f64; 4];
    let mut size = [0f64; 3];
    for (p, q) in a.iter().zip(b) {
        if !p.iter().chain(q).all(|v| v.is_finite()) || p[3] <= 0. || q[3] <= 0. {
            return None;
        }
        minimum = minimum.min(p[3]);
        for d in 0..4 {
            gap[d] = gap[d].max((p[d] - q[d]).abs());
        }
        for d in 0..3 {
            size[d] = size[d].max((q[d] / q[3]).abs());
        }
    }
    let mut err = 0.;
    for d in 0..3 {
        let e = (gap[d] + size[d] * gap[3]) / minimum;
        err += e * e;
    }
    err.is_finite().then(|| err.sqrt())
}

// Packed active cells, each with count homogeneous Bernstein controls.
// All arrays are disjoint and aligned, allocated by the exporter.
#[no_mangle]
unsafe extern "C" fn trim_projected_cells(
    cells: usize,
    count: usize,
    a: *const [f64; 4],
    b: *const [f64; 4],
    out: *mut f64,
) -> bool {
    if cells == 0
        || !(1..=361).contains(&count)
        || cells > 100000000 / count
        || a.is_null()
        || b.is_null()
        || out.is_null()
    {
        return false;
    }
    let (a, b, out) = unsafe {
        (
            slice::from_raw_parts(a, cells * count),
            slice::from_raw_parts(b, cells * count),
            slice::from_raw_parts_mut(out, cells),
        )
    };
    for ((p, q), e) in a.chunks_exact(count).zip(b.chunks_exact(count)).zip(out) {
        let Some(value) = projected(p, q) else {
            return false;
        };
        *e = value;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimax_with_a_locked_endpoint() {
        // A linear knot at 1/4. Keeping the left endpoint at 0
        // requires a correction to the right control and the midpoint.
        let t = [0., 0., 0.25, 1., 1.];
        let p = [[0.; 3], [0.5; 3], [1.; 3]];
        let mut out = [[0.; 3]; 2];
        assert!(!remove(&t, 1, 2, 0, 2, &p, &[0., 0.19, 0.19], &mut out));
        assert!(remove(&t, 1, 2, 0, 2, &p, &[0., 0.21, 0.21], &mut out));
        assert_eq!(out[0], [0.; 3]);
        assert!((out[1][0] - 1.2).abs() < 1.0e-13);
    }

    #[test]
    fn projective_bound_charges_a_denominator_change() {
        let a = [[1., 0., 0., 1.], [2., 0., 0., 1.]];
        let mut b = a;
        b[1][3] = 2.;
        assert!(projected(&a, &b).unwrap() >= 1.);
        b[1][3] = 0.;
        assert_eq!(projected(&a, &b), None);
        b[0][0] = f64::NAN;
        assert_eq!(projected(&b, &a), None);
    }
}

//! Normal correction in the product of the two parameter domains.
//! See TrimConstruction.rotate, annihilate, solve and minimum.
use super::contact::dot;
type V = [f64; 3];
type Q = [f64; 4];

fn inner(a: Q, b: Q) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

// Apply the same three-row Jacobi transformation to the residual.
// Working on rows of J directly avoids squaring the condition number.
fn orthogonalize(j: &mut [Q; 3], rhs: &mut V) -> Option<V> {
    for _ in 0..12 {
        let mut changed = false;
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            let (x, y) = (j[a], j[b]);
            let (xx, xy, yy) = (inner(x, x), inner(x, y), inner(y, y));
            if xy.abs() <= 8. * f64::EPSILON * (xx * yy).sqrt() {
                continue;
            }
            let d = yy - xx;
            let t = 2. * xy / (d + (d * d + 4. * xy * xy).sqrt().copysign(d));
            let c = 1. / (1. + t * t).sqrt();
            let s = c * t;
            j[a] = std::array::from_fn(|k| c * x[k] - s * y[k]);
            j[b] = std::array::from_fn(|k| s * x[k] + c * y[k]);
            let (u, v) = (rhs[a], rhs[b]);
            rhs[a] = c * u - s * v;
            rhs[b] = s * u + c * v;
            changed = true;
        }
        if !changed {
            return Some(j.map(|row| inner(row, row)));
        }
    }
    None
}

fn displacement(cols: [V; 4], mut rhs: V, cutoff: f64, limit: f64) -> Option<Q> {
    let lengths = cols.map(|v| dot(v, v).sqrt().max(1e-15));
    if !lengths.iter().all(|x| x.is_finite()) {
        return None;
    }
    let mut j = std::array::from_fn(|i| std::array::from_fn(|k| cols[k][i] / lengths[k]));
    let sq = orthogonalize(&mut j, &mut rhs)?;
    let largest = sq.into_iter().fold(0., f64::max);
    let solve = |r: f64| {
        let threshold = r * r * largest;
        let mut step = [0.; 4];
        for i in 0..3 {
            if (sq[i] - threshold).abs() <= 1e-8 * threshold {
                return None;
            }
            if sq[i] > threshold {
                let weight = rhs[i] / sq[i];
                for (x, c) in step.iter_mut().zip(j[i]) {
                    *x += weight * c;
                }
            }
        }
        Some(step)
    };
    let mut step = solve(cutoff)?;
    let length = inner(step, step).sqrt();
    if (length - 2. * limit).abs() < 1e-10 * limit {
        return None;
    }
    if length > 2. * limit {
        step = solve(0.1)?;
    }
    Some(std::array::from_fn(|k| step[k] / lengths[k]))
}

use super::{Axis, Net, MAX};

impl Net<'_> {
    fn local_jet(&self, u: f64, v: f64) -> Option<[V; 3]> {
        for (axis, t) in [(&self.u, u), (&self.v, v)] {
            // Match polynomial continuation of a clamped OCCT end
            // span. Far extrapolations and singular weights retry in OCCT.
            let (a, b) = (axis.degree, axis.count);
            let k = axis.knots;
            if !(k[a] - (k[a + 1] - k[a]) <= t && t <= k[b] + (k[b] - k[b - 1])) {
                return None;
            }
        }
        if self.weights.is_none() && self.u.degree <= 7 && self.v.degree <= 7 {
            return Some(self.jet([u, v]));
        }
        let (i, x) = self.u.rows::<{ MAX + 1 }>(u, false);
        let (j, y) = self.v.rows::<{ MAX + 1 }>(v, false);
        let mut h = [[0.; 4]; 3];
        for r in 0..=self.u.degree {
            for s in 0..=self.v.degree {
                let k = (i + r) * self.v.count + j + s;
                let w = self.weights.map_or(1., |a| a[k]);
                let p = self.poles[k];
                let coeff = [x[0][r] * y[0][s], x[1][r] * y[0][s], x[0][r] * y[1][s]];
                for (q, c) in h.iter_mut().zip(coeff) {
                    for d in 0..3 {
                        q[d] += c * w * p[d];
                    }
                    q[3] += c * w;
                }
            }
        }
        let w = h[0][3];
        if !w.is_finite() || w <= 0. {
            return None;
        }
        let p: V = std::array::from_fn(|i| h[0][i] / w);
        let d = |a: Q| std::array::from_fn(|i| (a[i] - p[i] * a[3]) / w);
        Some([p, d(h[1]), d(h[2])])
    }
}

fn norm(v: V) -> f64 {
    dot(v, v).sqrt()
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}

fn correct(
    a: &Net,
    b: &Net,
    start: Q,
    reach: f64,
    target: f64,
    cutoff: f64,
    keep_best: bool,
) -> Option<Q> {
    let mut x = start;
    let (mut nearest, mut best) = (start, f64::INFINITY);
    let (mut limit, mut origin) = (0., [0.; 3]);
    for k in 0..10 {
        let [p, u, v] = a.local_jet(x[0], x[1])?;
        let [q, s, t] = b.local_jet(x[2], x[3])?;
        let err = sub(p, q);
        let gap = norm(err);
        if !gap.is_finite() || gap > 1e150 || ![u, v, s, t].iter().flatten().all(|x| x.is_finite())
        {
            return None;
        }
        let mid = std::array::from_fn(|i| 0.5 * (p[i] + q[i]));
        if k == 0 {
            limit = 1e-6_f64.max(reach * 0.15).max(gap * 6.);
            origin = mid;
        }
        let travel = norm(sub(mid, origin));
        if (travel - limit).abs() < 1e-11 || (gap - target / 16.).abs() < 1e-11 {
            return None;
        }
        if travel > limit {
            return Some(start);
        }
        if gap < best {
            nearest = x;
            best = gap;
        }
        if gap < target / 16. {
            return Some(if keep_best {
                nearest
            } else if k < 9 {
                x
            } else {
                start
            });
        }
        let step = displacement([u, v, s.map(|z| -z), t.map(|z| -z)], err, cutoff, limit)?;
        for i in 0..4 {
            x[i] -= step[i];
        }
        if !x.iter().all(|v| v.is_finite()) {
            return None;
        }
    }
    Some(if keep_best { nearest } else { start })
}

#[repr(C)]
pub struct Patch {
    pu: usize,
    pv: usize,
    nu: usize,
    nv: usize,
    ku: *const f64,
    kv: *const f64,
    poles: *const V,
    weights: *const f64,
}

impl Patch {
    unsafe fn net(&self) -> Option<Net<'_>> {
        use std::slice::from_raw_parts as read;
        let axis = |degree: usize, count: usize, ptr: *const f64| {
            if !(1..=MAX).contains(&degree) || count <= degree {
                return None;
            }
            let knots = unsafe { read(ptr, count + degree + 1) };
            (knots[degree] < knots[degree + 1] && knots[count - 1] < knots[count]).then_some(Axis {
                degree,
                count,
                knots,
            })
        };
        let n = self.nu.checked_mul(self.nv)?;
        Some(Net {
            u: axis(self.pu, self.nu, self.ku)?,
            v: axis(self.pv, self.nv, self.kv)?,
            poles: unsafe { read(self.poles, n) },
            weights: (!self.weights.is_null()).then(|| unsafe { read(self.weights, n) }),
        })
    }
}

/// # Safety
/// Two live patches with the same aligned buffers and dimensions as
/// trim_points, n input seeds and reaches, n disjoint output quadruples.
/// A nonfinite row requests an independent reference solve from its seed.
#[no_mangle]
pub unsafe extern "C" fn trim_correct(
    patches: &[Patch; 2],
    n: usize,
    seeds: *const Q,
    reach: *const f64,
    target: f64,
    smooth: bool,
    keep_best: bool,
    out: *mut Q,
) -> bool {
    let (Some(a), Some(b)) = (unsafe { patches[0].net() }, unsafe { patches[1].net() }) else {
        return false;
    };
    let (seeds, reach, out) = unsafe {
        (
            std::slice::from_raw_parts(seeds, n),
            std::slice::from_raw_parts(reach, n),
            std::slice::from_raw_parts_mut(out, n),
        )
    };
    let cutoff = if smooth { 0.001 } else { 1e-5 };
    for ((&x, &r), y) in seeds.iter().zip(reach).zip(out) {
        *y = correct(&a, &b, x, r, target, cutoff, keep_best).unwrap_or([f64::NAN; 4]);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimum_and_rank_loss() {
        let x = [1., 0., 0.];
        let y = [0., 1., 0.];
        let z = [0., 0., 1.];
        let step = displacement([x, y, z, x], [2., 3., 4.], 1e-5, 100.).unwrap();
        assert_eq!(step, [1., 3., 4., 1.]);
        let step = displacement([x, y, x, y], [2., 6., 9.], 1e-5, 100.).unwrap();
        assert_eq!(step, [1., 3., 1., 3.]);
        assert!(displacement([[0.; 3]; 4], x, 1e-5, 1.).is_none());
    }

    #[test]
    fn oblique_rows_and_scaling() {
        let cols = [[2., 0., 0.], [0., 3., 0.], [0., 0., 4.], [2., 2., 2.]];
        let rhs = [1., -3., 2.];
        let step = displacement(cols, rhs, 1e-5, 100.).unwrap();
        for j in 0..3 {
            let actual: f64 = (0..4).map(|k| cols[k][j] * step[k]).sum();
            assert!((actual - rhs[j]).abs() < 1e-13);
        }
        // The normalized displacement is perpendicular to the kernel.
        assert!(step[3].abs() < 1e-13);
    }
}

// Solve in the section through the paired chord midpoint. Project
// the rows first so that even a rank-two tangency cannot produce
// a longitudinal Newton step. See PairedSection.lean.
fn section_step(cols: [V; 4], mut rhs: V, n: Q, cutoff: f64) -> Option<Q> {
    let project = |row: Q| {
        let along = inner(row, n);
        std::array::from_fn(|k| row[k] - along * n[k])
    };
    let mut rows = std::array::from_fn(|i| project(cols.map(|c| c[i])));
    let sq = orthogonalize(&mut rows, &mut rhs)?;
    let threshold = cutoff * cutoff * sq.into_iter().fold(0., f64::max);
    let mut step = [0.; 4];
    for i in 0..3 {
        if sq[i] > threshold {
            let w = rhs[i] / sq[i];
            for (v, entry) in step.iter_mut().zip(rows[i]) {
                *v += w * entry;
            }
        }
    }
    Some(project(step))
}

fn midpoint(a: &Net, b: &Net, l: Q, r: Q, scale: Q, axis: usize) -> Option<Q> {
    let chord = std::array::from_fn(|k| (r[k] - l[k]) / scale[k]);
    let len = inner(chord, chord).sqrt();
    if !(len > 0. && len.is_finite()) {
        return None;
    }
    let fixed = axis < 4;
    let normal = if fixed {
        std::array::from_fn(|k| if k == axis { 1. } else { 0. })
    } else {
        chord.map(|v| v / len)
    };
    let mid: Q = std::array::from_fn(|k| (l[k] + r[k]) * 0.5);
    let mut x = mid;
    let (mut best, mut gap) = (mid, f64::INFINITY);
    for _ in 0..24 {
        let [p, u, v] = a.local_jet(x[0], x[1])?;
        let [q, s, t] = b.local_jet(x[2], x[3])?;
        let d = sub(q, p);
        let error = norm(d);
        if error < gap {
            best = x;
            gap = error;
        }
        if error < 1e-8 {
            break;
        }
        let jets = [u, v, s.map(|v| -v), t.map(|v| -v)];
        let cols = std::array::from_fn(|k| jets[k].map(|v| v * scale[k]));
        let mut step = section_step(cols, d, normal, if fixed { 1e-10 } else { 1e-6 })?;
        if !fixed && inner(step, step) > 0.25 * len * len {
            step = section_step(cols, d, normal, 0.01)?;
        }
        if inner(step, step) < 1e-28 {
            break;
        }
        x = std::array::from_fn(|k| x[k] + scale[k] * step[k]);
        let offset = std::array::from_fn(|k| (x[k] - mid[k]) / scale[k]);
        if !x.iter().all(|v| v.is_finite())
            || (!fixed && inner(offset, offset) > 0.5625 * len * len)
        {
            break;
        }
    }
    (gap < 1e-6).then_some(best)
}

/// # Safety
/// The descriptors obey trim_correct's contract. The n input pairs
/// and n output rows are aligned, live and disjoint. Axis 4 selects
/// a section perpendicular to the normalized material chord.
#[no_mangle]
pub unsafe extern "C" fn trim_section_midpoints(
    patches: &[Patch; 2],
    n: usize,
    pairs: *const [Q; 2],
    scale: &Q,
    axis: usize,
    out: *mut Q,
) -> bool {
    let (Some(a), Some(b)) = (unsafe { patches[0].net() }, unsafe { patches[1].net() }) else {
        return false;
    };
    if axis > 4 || !scale.iter().all(|s| *s > 0. && s.is_finite()) {
        return false;
    }
    for i in 0..n {
        let [l, r] = unsafe { *pairs.add(i) };
        let point = midpoint(&a, &b, l, r, *scale, axis).unwrap_or([f64::NAN; 4]);
        unsafe {
            out.add(i).write(point);
        }
    }
    true
}

#[test]
fn physical_correction_preserves_common_section_at_rank_loss() {
    let cols = [[1., 0., 0.], [0., 1., 0.], [-1., 0., 0.], [0., -1., 0.]];
    let u = std::f64::consts::FRAC_1_SQRT_2;
    let n = [u, 0., u, 0.];
    let step = section_step(cols, [2., 4., 8.], n, 1e-6).unwrap();
    assert_eq!(step, [1., 2., -1., -2.]);
    assert!(inner(n, step).abs() < 1e-14);
    let along = section_step(cols, [2., 4., 0.], [1., 0., 0., 0.], 1e-10).unwrap();
    assert_eq!(along, [0., 2., -2., -2.]);
}

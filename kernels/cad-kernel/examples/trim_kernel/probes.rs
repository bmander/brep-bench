//! Reproject a world-space sample onto a nonrational tensor patch.
//! See ChartRefinement.row and ChartRefinement.reciprocal.
use super::contact::{cross, dot};
use super::{Axis, Net};
type V = [f64; 3];

fn step(a: V, b: V, r: V) -> Option<[f64; 2]> {
    let n = cross(a, b);
    let area = dot(n, n);
    let scale = dot(a, a) + dot(b, b);
    // Leave ill-conditioned, rank-deficient and nonfinite rows to SVD.
    if !area.is_finite() || area <= 1e-10 * scale * scale {
        return None;
    }
    let d = [dot(cross(b, n), r) / area, dot(cross(n, a), r) / area];
    d.iter().all(|x| x.is_finite()).then_some(d)
}

impl Net<'_> {
    pub(super) fn jet(&self, [u, v]: [f64; 2]) -> [V; 3] {
        let (i, x) = self.u.rows::<8>(u, false);
        let (j, y) = self.v.rows::<8>(v, false);
        let mut out = [[0.; 3]; 3];
        for r in 0..=self.u.degree {
            let base = (i + r) * self.v.count + j;
            let mut row = [0.; 3];
            let mut dy = [0.; 3];
            for s in 0..=self.v.degree {
                let p = self.poles[base + s];
                for d in 0..3 {
                    row[d] += y[0][s] * p[d];
                    dy[d] += y[1][s] * p[d];
                }
            }
            for d in 0..3 {
                out[0][d] += x[0][r] * row[d];
                out[1][d] += x[1][r] * row[d];
                out[2][d] += x[0][r] * dy[d];
            }
        }
        out
    }
    fn errors(&self, mut q: [f64; 2], target: V) -> Option<[f64; 2]> {
        let mut raw = 0.;
        for iteration in 0..4 {
            let [p, a, b] = self.jet(q);
            let r = std::array::from_fn(|d| p[d] - target[d]);
            if iteration == 0 {
                raw = dot(r, r).sqrt();
            }
            let delta = step(a, b, r)?;
            for (j, axis) in [&self.u, &self.v].into_iter().enumerate() {
                q[j] = (q[j] - delta[j].clamp(-0.0005, 0.0005))
                    .clamp(axis.knots[axis.degree], axis.knots[axis.count]);
            }
        }
        let p = self.point(q)?;
        let r = std::array::from_fn(|d| p[d] - target[d]);
        Some([dot(r, r).sqrt(), raw])
    }
}

/// # Safety
/// All buffers must be live, aligned and contiguous. The two clamped
/// knot arrays have count+degree+1 entries. Poles are nu by nv, with
/// the second index contiguous. Each sample array has n entries and
/// the output is disjoint. Nonfinite results request the reference path.
#[no_mangle]
pub unsafe extern "C" fn trim_chart_errors(
    pu: usize,
    pv: usize,
    nu: usize,
    nv: usize,
    ku: *const f64,
    kv: *const f64,
    poles: *const V,
    n: usize,
    uv: *const [f64; 2],
    target: *const V,
    out: *mut [f64; 2],
) -> bool {
    if !(1..=7).contains(&pu) || !(1..=7).contains(&pv) || nu <= pu || nv <= pv {
        return false;
    }
    let (net, uv, points, out) = unsafe {
        use std::slice::{from_raw_parts as read, from_raw_parts_mut as write};
        (
            Net {
                u: Axis {
                    degree: pu,
                    count: nu,
                    knots: read(ku, nu + pu + 1),
                },
                v: Axis {
                    degree: pv,
                    count: nv,
                    knots: read(kv, nv + pv + 1),
                },
                poles: read(poles, nu * nv),
                weights: None,
            },
            read(uv, n),
            read(target, n),
            write(out, n),
        )
    };
    for a in [&net.u, &net.v] {
        let b = a.knots;
        if !(b[a.degree] < b[a.degree + 1] && b[a.count - 1] < b[a.count]) {
            return false;
        }
    }
    for ((&q, &p), dst) in uv.iter().zip(points).zip(out) {
        *dst = net.errors(q, p).unwrap_or([f64::NAN; 2]);
    }
    true
}

#[test]
fn reciprocal_correction() {
    let a = [2., 0., 0.];
    let b = [1., 2., 0.];
    assert_eq!(step(a, b, [4., 4., 9.]), Some([1., 2.]));
    assert_eq!(step(a, a, b), None);
    assert_eq!(step(a, [1., 1e-9, 0.], b), None);
}

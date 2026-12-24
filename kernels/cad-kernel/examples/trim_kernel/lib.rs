//! Local tensor contractions for analytical trim probes. The Python
//! exporter owns all buffers. No OCCT handles or global mutable state.
use std::slice;
mod atlas;
mod adaptive;
mod circular;
mod contact;
mod correspondence;
mod correction;
mod degrees;
mod complexity;
mod folds;
mod graph_sew;
mod seam;
mod tensor;
mod transport;
mod eliminate;
mod grouped;
mod paired_gram;
mod fit_blocks;
mod removal_projection;
mod curve_guard;
mod inlay;
mod rim;
mod natural;
mod partition;
mod probes;
mod profile;
mod projection;
mod ruling;
mod sections;
mod surgery;
mod trimmed;
mod transverse;
mod wire;

const MAX: usize = 25; // maximum OCCT B-spline degree

struct Axis<'a> {
    knots: &'a [f64],
    degree: usize,
    count: usize,
}

impl Axis<'_> {
    // Transposed de Boor triangle (SweepTrim.stencilStep). At level k
    // entries 0..=k correspond to poles span-k..=span. The denominators
    // straddle the selected nonempty span even at repeated knots.
    fn basis(&self, x: f64, w: &mut [f64; MAX + 1]) -> Option<usize> {
        let p = self.degree;
        let t = self.knots;
        if !(t[p] <= x && x <= t[self.count]) {
            return None;
        }
        let span = if x == t[self.count] {
            self.count - 1
        } else {
            p + t[p + 1..self.count].partition_point(|&k| k <= x)
        };
        w[0] = 1.;
        for k in 1..=p {
            let mut carry = 0.;
            for (j, weight) in w[..k].iter_mut().enumerate() {
                let lo = t[span + 1 + j - k];
                let hi = t[span + 1 + j];
                let c = *weight / (hi - lo);
                *weight = carry + (hi - x) * c;
                carry = (x - lo) * c;
            }
            w[k] = carry;
        }
        Some(span - p)
    }
}

struct Net<'a> {
    u: Axis<'a>,
    v: Axis<'a>,
    poles: &'a [[f64; 3]],
    weights: Option<&'a [f64]>,
}

impl Net<'_> {
    fn point(&self, [u, v]: [f64; 2]) -> Option<[f64; 3]> {
        let mut a = [0.; MAX + 1];
        let mut b = [0.; MAX + 1];
        let i = self.u.basis(u, &mut a)?;
        let j = self.v.basis(v, &mut b)?;
        let mut sum = [0.; 3];
        let mut mass = 0.;
        for (r, &ur) in a[..=self.u.degree].iter().enumerate() {
            let base = (i + r) * self.v.count + j;
            let mut row = [0.; 3];
            let mut weight = 0.;
            for (s, &vs) in b[..=self.v.degree].iter().enumerate() {
                let c = if let Some(w) = self.weights {
                    let wc = w[base + s] * vs;
                    weight += wc;
                    wc
                } else {
                    vs
                };
                let pole = self.poles[base + s];
                for d in 0..3 {
                    row[d] += c * pole[d];
                }
            }
            mass += ur * weight;
            for d in 0..3 {
                sum[d] += ur * row[d];
            }
        }
        if self.weights.is_some() {
            if !mass.is_finite() || mass <= 0. {
                return None;
            }
            for value in &mut sum {
                *value /= mass;
            }
        }
        sum.iter().all(|x| x.is_finite()).then_some(sum)
    }
}

/// Evaluate an immutable nonperiodic tensor product at n UV pairs.
/// A false result invalidates the whole batch. A NaN row requires
/// OCCT evaluation (e.g. continuation past a bounded parameter).
///
/// # Safety
/// All pointers except an optional null weight pointer must refer to
/// aligned, contiguous, live buffers of the indicated lengths. Knots
/// contain count + degree + 1 entries per axis. Poles and optional
/// weights are row major with nu * nv entries. out must be exclusive.
#[no_mangle]
pub unsafe extern "C" fn trim_points(
    pu: usize,
    pv: usize,
    nu: usize,
    nv: usize,
    ku: *const f64,
    kv: *const f64,
    poles: *const [f64; 3],
    weights: *const f64,
    n: usize,
    uv: *const [f64; 2],
    out: *mut [f64; 3],
) -> bool {
    if pu > MAX || pv > MAX || nu <= pu || nv <= pv {
        return false;
    }
    // SAFETY: buffer lengths and exclusivity as documented above.
    let net = unsafe {
        Net {
            u: Axis {
                degree: pu,
                count: nu,
                knots: slice::from_raw_parts(ku, nu + pu + 1),
            },
            v: Axis {
                degree: pv,
                count: nv,
                knots: slice::from_raw_parts(kv, nv + pv + 1),
            },
            poles: slice::from_raw_parts(poles, nu * nv),
            weights: (!weights.is_null()).then(|| slice::from_raw_parts(weights, nu * nv)),
        }
    };
    let inputs = unsafe { slice::from_raw_parts(uv, n) };
    let outputs = unsafe { slice::from_raw_parts_mut(out, n) };
    for (&q, dst) in inputs.iter().zip(outputs) {
        *dst = net.point(q).unwrap_or([f64::NAN; 3]);
    }
    true
}

// SweepTrim.raySlab, after reflecting axes with negative direction.
// Expand after both subtraction and division, before intersecting
// the three closed slabs. Callers use the actual direction of gp_Lin.
fn slab(origin: [f64; 3], dir: [f64; 3], bounds: [[f64; 3]; 2]) -> Option<[f64; 2]> {
    let mut lo = f64::NEG_INFINITY;
    let mut hi = f64::INFINITY;
    for i in 0..3 {
        let d = dir[i];
        let x = origin[i];
        let (a, b) = (bounds[0][i], bounds[1][i]);
        if !(x.is_finite() && d.is_finite() && d != 0. && a.is_finite() && b.is_finite() && a <= b)
        {
            return None;
        }
        let (l, h) = if d > 0. {
            (a - x, b - x)
        } else {
            (x - b, x - a)
        };
        lo = lo.max((l.next_down() / d.abs()).next_down());
        hi = hi.min((h.next_up() / d.abs()).next_up());
    }
    (lo.is_finite() && hi.is_finite()).then_some([lo, hi])
}

/// Intersect m lines through a witness with n conservative face boxes.
/// # Safety
/// Inputs are live contiguous arrays of the indicated sizes. The output
/// is an exclusive buffer of m*n pairs, one per line and box.
#[no_mangle]
pub unsafe extern "C" fn trim_slabs(
    m: usize,
    n: usize,
    point: *const [f64; 3],
    directions: *const [f64; 3],
    boxes: *const [[f64; 3]; 2],
    out: *mut [f64; 2],
) -> bool {
    let (origin, dirs, bounds, intervals) = unsafe {
        (
            *point,
            slice::from_raw_parts(directions, m),
            slice::from_raw_parts(boxes, n),
            slice::from_raw_parts_mut(out, m * n),
        )
    };
    for (i, &dir) in dirs.iter().enumerate() {
        for (j, &bbox) in bounds.iter().enumerate() {
            let Some(pair) = slab(origin, dir, bbox) else {
                return false;
            };
            intervals[i * n + j] = pair;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_knots_and_endpoints() {
        let axis = Axis {
            knots: &[0., 0., 0., 0.2, 0.2, 1., 1., 1.],
            degree: 2,
            count: 5,
        };
        let mut row = [0.; MAX + 1];
        for (x, first, coeff) in [
            (0., 0, [1., 0., 0.]),
            (0.1, 0, [0.25, 0.5, 0.25]),
            (0.2, 2, [1., 0., 0.]),
            (1., 2, [0., 0., 1.]),
        ] {
            assert_eq!(axis.basis(x, &mut row), Some(first));
            assert_eq!(&row[..3], &coeff);
        }
        for x in [-1., 1.0000001, f64::NAN] {
            assert_eq!(axis.basis(x, &mut row), None);
        }
    }

    #[test]
    fn rational_tensor_and_local_support() {
        let u = Axis {
            knots: &[0., 0., 1., 2., 2.],
            degree: 1,
            count: 3,
        };
        let v = Axis {
            knots: &[0., 0., 1., 1.],
            degree: 1,
            count: 2,
        };
        let mut net = Net {
            u,
            v,
            poles: &[
                [0.; 3],
                [0., 1., 0.],
                [1., 0., 0.],
                [1., 1., 1.],
                [f64::NAN; 3],
                [f64::NAN; 3],
            ],
            weights: None,
        };
        assert_eq!(net.point([0.5, 0.5]), Some([0.5, 0.5, 0.25]));
        net.weights = Some(&[1., 1., 1., 5., 1., 1.]);
        assert_eq!(net.point([0.5, 0.5]), Some([0.75, 0.75, 0.625]));
        assert_eq!(net.point([1.5, 0.5]), None);
    }

    #[test]
    fn conservative_slabs_and_reflection() {
        let boxes = [[0.; 3], [1.; 3]];
        let a = slab([-1., 2., 0.], [1., -1., 1.], boxes).unwrap();
        // Grazes a corner at exactly t=1.
        assert!(a[0] < 1. && a[1] > 1.);
        assert_eq!(
            slab([-1., 2., 0.], [-1., 1., -1.], boxes),
            Some([-a[1], -a[0]])
        );
        let miss = slab([-1., 2., 0.], [1., 1., 1.], boxes).unwrap();
        assert!(miss[0] > miss[1]);
        assert!(slab([0.; 3], [0., 1., 1.], boxes).is_none());
    }
}

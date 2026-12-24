//! Position and first two derivatives in a single local support traversal.
//! Unlike trim probes, chart construction needs polynomial continuation
//! outside an end knot. Use the end span and leave the parameter unchanged.
use super::Axis;

type Vec3 = [f64; 3];

pub(super) fn cross([a, b, c]: Vec3, [x, y, z]: Vec3) -> Vec3 {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}
pub(super) fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn add(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}

impl Axis<'_> {
    // The degree p-2 triangle is common to all three rows. The
    // derivative replaces a blend by its signed knot difference.
    pub(super) fn rows<const N: usize>(&self, x: f64, second: bool) -> (usize, [[f64; N]; 3]) {
        let p = self.degree;
        let t = self.knots;
        let offset = t[p + 1..self.count].partition_point(|&k| k <= x);
        let mut rows = [[0.; N]; 3];
        rows[0][0] = 1.;
        for k in 1..=p {
            if k + 1 == p && second {
                rows[2] = rows[0];
            }
            if k == p {
                rows[1] = rows[0];
            }
            let mut carry = 0.;
            for j in 0..k {
                let lo = t[offset + p + 1 + j - k];
                let hi = t[offset + p + 1 + j];
                let c = rows[0][j] / (hi - lo);
                rows[0][j] = carry + (hi - x) * c;
                carry = (x - lo) * c;
            }
            rows[0][k] = carry;
            for d in 1..=if second { 2 } else { 1 } {
                if k + d <= p {
                    continue;
                }
                let mut carry = 0.;
                for j in 0..k {
                    let a = offset + p + 1 + j;
                    let c = (k as f64 * rows[d][j]) / (t[a] - t[a - k]);
                    rows[d][j] = carry - c;
                    carry = c;
                }
                rows[d][k] = carry;
            }
        }
        (offset, rows)
    }
}

struct Surface<'a> {
    u: Axis<'a>,
    v: Axis<'a>,
    poles: &'a [[f64; 4]],
}

impl Surface<'_> {
    fn jet(&self, u: f64, v: f64) -> [[f64; 4]; 6] {
        let (i, a) = self.u.rows::<4>(u, true);
        let (j, b) = self.v.rows::<4>(v, true);
        let mut out = [[0.; 4]; 6];
        for r in 0..=self.u.degree {
            for s in 0..=self.v.degree {
                let h = self.poles[(i + r) * self.v.count + j + s];
                let weights = [
                    a[0][r] * b[0][s],
                    a[1][r] * b[0][s],
                    a[0][r] * b[1][s],
                    a[2][r] * b[0][s],
                    a[1][r] * b[1][s],
                    a[0][r] * b[2][s],
                ];
                for (dst, c) in out.iter_mut().zip(weights) {
                    for d in 0..4 {
                        dst[d] += c * h[d];
                    }
                }
            }
        }
        out
    }
}

type Twist = [f64; 6];
struct Motion<'a> {
    t: Axis<'a>,
    coefficients: &'a [Twist],
}
impl Motion<'_> {
    fn sample(&self, time: f64) -> [Twist; 2] {
        let (start, rows) = self.t.rows::<10>(time, false);
        let mut out = [[0.; 6]; 2];
        for j in 0..=self.t.degree {
            let c = self.coefficients[start + j];
            for k in 0..2 {
                for d in 0..6 {
                    out[k][d] += rows[k][j] * c[d];
                }
            }
        }
        out
    }
}

// Pair the linear and angular parts before contraction so a single
// time span supplies both the velocity and its time derivative.
fn velocity([x, y, z, a, b, c]: Twist, p: Vec3) -> Vec3 {
    add([x, y, z], cross([a, b, c], p))
}

fn contact([q, hu, hv, huu, huv, hvv]: [[f64; 4]; 6], [tw, rate]: [Twist; 2]) -> [f64; 7] {
    let p: Vec3 = std::array::from_fn(|i| q[i] / q[3]);
    let project = |h: [f64; 4]| -> Vec3 { std::array::from_fn(|i| h[i] - p[i] * h[3]) };
    let (a, b) = (project(hu), project(hv));
    let n = cross(a, b);
    let w = velocity(tw, p);
    let partial = |d: Vec3, du: Vec3, dv: Vec3| {
        let dx = d.map(|s| s / q[3]);
        let da = std::array::from_fn(|i| du[i] - dx[i] * hu[3]);
        let db = std::array::from_fn(|i| dv[i] - dx[i] * hv[3]);
        let dn = add(cross(da, b), cross(a, db));
        dot(dn, w) + dot(n, cross([tw[3], tw[4], tw[5]], dx))
    };
    let ab = project(huv);
    [
        p[0],
        p[1],
        p[2],
        dot(n, w),
        partial(a, project(huu), ab),
        partial(b, ab, project(hvv)),
        dot(n, velocity(rate, p)),
    ]
}

/// # Safety
/// All pointers in these batch functions must be aligned, live and
/// contiguous for the documented sizes. Each motion has nt rows of
/// six doubles and nt+pt+1 knots. Outputs must be exclusively borrowed.
unsafe fn motion<'a>(pt: usize, nt: usize, kt: *const f64, coeff: *const Twist) -> Motion<'a> {
    Motion {
        t: Axis {
            degree: pt,
            count: nt,
            knots: unsafe { std::slice::from_raw_parts(kt, nt + pt + 1) },
        },
        coefficients: unsafe { std::slice::from_raw_parts(coeff, nt) },
    }
}

/// # Safety
/// See motion. times and out have n entries each.
#[no_mangle]
pub unsafe extern "C" fn chart_twist(
    pt: usize,
    nt: usize,
    kt: *const f64,
    coeff: *const Twist,
    n: usize,
    times: *const f64,
    out: *mut [Twist; 2],
) -> bool {
    if !(1..=9).contains(&pt) || nt <= pt {
        return false;
    }
    let path = unsafe { motion(pt, nt, kt, coeff) };
    let input = unsafe { std::slice::from_raw_parts(times, n) };
    let output = unsafe { std::slice::from_raw_parts_mut(out, n) };
    for (&t, dst) in input.iter().zip(output) {
        *dst = path.sample(t);
    }
    true
}

/// # Safety
/// See motion. The homogeneous grid is nu by nv in row-major order.
/// Each knot vector has count+degree+1 entries. Input and output
/// have n entries of three and seven doubles respectively.
#[no_mangle]
pub unsafe extern "C" fn chart_contact(
    pt: usize,
    nt: usize,
    kt: *const f64,
    coeff: *const Twist,
    pu: usize,
    pv: usize,
    nu: usize,
    nv: usize,
    ku: *const f64,
    kv: *const f64,
    poles: *const [f64; 4],
    n: usize,
    uvt: *const Vec3,
    out: *mut [f64; 7],
) -> bool {
    if !(1..=9).contains(&pt)
        || nt <= pt
        || !(2..=3).contains(&pu)
        || !(2..=3).contains(&pv)
        || nu <= pu
        || nv <= pv
    {
        return false;
    }
    let path = unsafe { motion(pt, nt, kt, coeff) };
    let sheet = Surface {
        u: Axis {
            degree: pu,
            count: nu,
            knots: unsafe { std::slice::from_raw_parts(ku, nu + pu + 1) },
        },
        v: Axis {
            degree: pv,
            count: nv,
            knots: unsafe { std::slice::from_raw_parts(kv, nv + pv + 1) },
        },
        poles: unsafe { std::slice::from_raw_parts(poles, nu * nv) },
    };
    let input = unsafe { std::slice::from_raw_parts(uvt, n) };
    let output = unsafe { std::slice::from_raw_parts_mut(out, n) };
    for (&[u, v, t], dst) in input.iter().zip(output) {
        *dst = contact(sheet.jet(u, v), path.sample(t));
    }
    true
}

//! Homogeneous quadratic profiles in (u,time) coordinates. Compute
//! g and g_v directly in registers, sharing one row across times.
use super::contact::{add, cross, dot};
type V = [f64; 3];
type H = [f64; 4];
type Row = [H; 3];

fn evaluate(h: Row, a: Row, speed: V, spin: V, v: f64) -> (V, f64, f64) {
    let t = 1. - v;
    let quad = |p: Row| -> H {
        std::array::from_fn(|j| t * t * p[0][j] + 2. * v * t * p[1][j] + v * v * p[2][j])
    };
    let diff = |p: Row| -> H {
        std::array::from_fn(|j| 2. * (t * (p[1][j] - p[0][j]) + v * (p[2][j] - p[1][j])))
    };
    let q = quad(h);
    let p: V = std::array::from_fn(|i| q[i] / q[3]);
    let project = |r: H| -> V { std::array::from_fn(|i| r[i] - p[i] * r[3]) };
    let hv = diff(h);
    let (x, y) = (project(quad(a)), project(hv));
    let dv = y.map(|r| r / q[3]);
    let n = cross(x, y);
    let second = project(std::array::from_fn(|i| {
        2. * (h[0][i] - 2. * h[1][i] + h[2][i])
    }));
    // The omitted -dv * hu.w term in x_v is parallel to y.
    // See ChartRefinement.parallelTerm.
    let dn = add(
        cross(project(diff(a)), y),
        cross(x, std::array::from_fn(|i| second[i] - dv[i] * hv[3])),
    );
    let w = add(speed, cross(spin, p));
    let d = dot(dn, w) + dot(n, cross(spin, dv));
    (p, dot(n, w) / d, d)
}

/// # Safety
/// h and a each contain nu homogeneous quadratic rows, speed and
/// spin each contain nt vectors. seed and out are disjoint writable
/// arrays of nu*nt scalars and vectors. All slices are aligned, live
/// and contiguous. A failed solve invalidates the entire output.
#[no_mangle]
pub unsafe extern "C" fn trim_profile_grid(
    nu: usize,
    nt: usize,
    h: *const Row,
    a: *const Row,
    speed: *const V,
    spin: *const V,
    seed: *mut f64,
    out: *mut V,
) -> bool {
    if nu == 0 || nt == 0 {
        return false;
    }
    let Some(n) = nu.checked_mul(nt) else {
        return false;
    };
    let (h, a, speed, spin, v, out) = unsafe {
        use std::slice::{from_raw_parts as read, from_raw_parts_mut as write};
        (
            read(h, nu),
            read(a, nu),
            read(speed, nt),
            read(spin, nt),
            write(seed, n),
            write(out, n),
        )
    };
    if n >= 4096 {
        // A single common iteration must satisfy every station.
        // Probe a tensor subset, including both ends, before solving
        // a large chart. This pass can reject, never accept a grid.
        // See ProfileSubset.lean.
        let rows = subset(nu, 32);
        let cols = subset(nt, 16);
        let mut guess = Vec::with_capacity(rows.len() * cols.len());
        for &i in &rows {
            for &j in &cols {
                guess.push(v[i * nt + j]);
            }
        }
        let take = |a: &[Row]| rows.iter().map(|&i| a[i]).collect::<Vec<_>>();
        let pick = |a: &[V]| cols.iter().map(|&i| a[i]).collect::<Vec<_>>();
        if !iterate(
            &take(h),
            &take(a),
            &pick(speed),
            &pick(spin),
            &mut guess,
            None,
        ) {
            return false;
        }
    }
    iterate(h, a, speed, spin, v, Some(out))
}

fn subset(n: usize, limit: usize) -> Vec<usize> {
    if n <= limit {
        (0..n).collect()
    } else {
        (0..limit).map(|i| i * (n - 1) / (limit - 1)).collect()
    }
}

fn iterate(
    h: &[Row],
    a: &[Row],
    speed: &[V],
    spin: &[V],
    v: &mut [f64],
    mut out: Option<&mut [V]>,
) -> bool {
    let (nu, nt) = (h.len(), speed.len());
    // Match the reference's whole-grid stopping rule: even converged
    // nodes take the same number of steps as their neighbours.
    for _ in 0..12 {
        let mut done = true;
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        let mut bounded = true;
        for i in 0..nu {
            for j in 0..nt {
                let k = i * nt + j;
                let (p, step, d) = evaluate(h[i], a[i], speed[j], spin[j], v[k]);
                if !step.is_finite() || !d.is_finite() || !p.iter().all(|x| x.is_finite()) {
                    return false;
                }
                done &= step.abs() < 1e-11;
                lo = lo.min(d);
                hi = hi.max(d);
                bounded &= (-1.0..=2.0).contains(&v[k]);
                if let Some(dst) = out.as_deref_mut() {
                    dst[k] = p;
                }
                v[k] -= step.clamp(-0.25, 0.25);
            }
        }
        if done {
            if out.is_some() {
                return bounded && lo * hi > 0.;
            }
            // An early convergence of the subset alone does not
            // determine where the full solve would stop.
            if bounded && (lo > 0. || hi < 0.) {
                return true;
            }
        }
    }
    false
}

#[test]
fn rational_normal_speed_derivative() {
    let h = [[0., 0., 0., 1.], [0., 0.4, 0., 0.8], [0., 1., 1., 1.]];
    let a = [[1., 0., 0., 0.], [0.8, 0., 0., 0.], [1., 0., 0., 0.]];
    let speed = [1., 2., 3.];
    let spin = [-0.3, 0.2, 0.7];
    let sample = |v| evaluate(h, a, speed, spin, v);
    let g = |v| {
        let (_, step, d) = sample(v);
        step * d
    };
    for t in [-0.1, 0., 0.33, 0.85, 1.02] {
        let slope = (g(t + 1e-6) - g(t - 1e-6)) / 2e-6;
        assert!((slope - sample(t).2).abs() < 1e-8);
    }
}

#[test]
fn subset_preserves_full_grid_and_never_accepts_a_missed_pivot() {
    let (nu, nt) = (129, 64);
    let h: Vec<_> = (0..nu)
        .map(|i| {
            let x = i as f64;
            [[x, 0., 0., 1.], [x, 0.5, 0., 1.], [x, 1., 1., 1.]]
        })
        .collect();
    let a = vec![[[1., 0., 0., 0.]; 3]; nu];
    let mut speed: Vec<_> = (0..nt)
        .map(|j| [0., 1., 2. * j as f64 / nt as f64])
        .collect();
    let spin = vec![[0.; 3]; nt];
    let seed: Vec<_> = (0..nu * nt)
        .map(|i| if i % 3 == 0 { 1.8 } else { 0. })
        .collect();
    let cols = subset(nt, 16);
    assert!(!cols.contains(&1));
    for pass in 0..3 {
        if pass == 1 {
            speed[1] = [0.; 3];
        }
        if pass == 2 {
            speed[1] = [0., 1., 0.];
            speed[nt - 1] = [0., -1., 0.];
        }
        let mut expected = vec![[0.; 3]; nu * nt];
        let mut actual = expected.clone();
        let ok = iterate(
            &h,
            &a,
            &speed,
            &spin,
            &mut seed.clone(),
            Some(&mut expected),
        );
        assert_eq!(ok, pass == 0);
        let got = unsafe {
            trim_profile_grid(
                nu,
                nt,
                h.as_ptr(),
                a.as_ptr(),
                speed.as_ptr(),
                spin.as_ptr(),
                seed.clone().as_mut_ptr(),
                actual.as_mut_ptr(),
            )
        };
        assert_eq!(got, ok);
        if ok {
            assert_eq!(actual, expected);
        }
    }
}

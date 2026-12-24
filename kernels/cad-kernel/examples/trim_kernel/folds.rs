//! Local steps for ContactFolds. The caller chooses the section,
//! evaluates the contact jets and checks convergence and visibility.
type V = [f64; 3];
fn cross([a, b, c]: V, [x, y, z]: V) -> V {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}
fn dot(a: V, b: V) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}

fn correction(a: V, b: V, normal: V, f: f64, h: f64) -> Option<V> {
    let determinant = dot(cross(a, b), normal);
    let scale = dot(a, a).sqrt() * dot(b, b).sqrt() * dot(normal, normal).sqrt();
    if !determinant.is_finite() || !scale.is_finite() || determinant.abs() <= 1e-12 * scale {
        return None;
    }
    let u = cross(b, normal);
    let v = cross(normal, a);
    let step = std::array::from_fn(|i| (f * u[i] + h * v[i]) / determinant);
    step.iter().all(|x| x.is_finite()).then_some(step)
}

/// # Safety
/// Input contains eleven aligned doubles, output three disjoint writable doubles.
#[no_mangle]
pub unsafe extern "C" fn trim_fold_correct(input: *const [f64; 11], out: *mut V) -> bool {
    let [p, q, r, a, b, c, i, j, k, f, h] = *input;
    match correction([p, q, r], [a, b, c], [i, j, k], f, h) {
        Some(step) => {
            out.write(step);
            true
        }
        None => false,
    }
}

/// # Safety
/// Input points to n aligned [g,g_v,g_t,shear] rows, output to n
/// disjoint writable rows of [Newton step, oriented derivative].
#[no_mangle]
pub unsafe extern "C" fn trim_fold_steps(n: usize, input: *const [f64; 4], out: *mut [f64; 2]) {
    for i in 0..n {
        let [g, gv, gt, s] = *input.add(i);
        let pivot = gt + s * gv;
        out.add(i)
            .write([if pivot == 0. { f64::NAN } else { g / pivot }, pivot]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transverse_predictor_and_singular_rejection() {
        let a = [2., -3., 0.04];
        let b = [1., 0.4, -0.1];
        let n = cross(a, b);
        let s = correction(a, b, n, 0.7, -0.3).unwrap();
        assert!(
            (dot(a, s) - 0.7).abs() < 1e-14
                && (dot(b, s) + 0.3).abs() < 1e-14
                && dot(n, s).abs() < 1e-14
        );
        assert!(correction(a, a, n, 1., 2.).is_none());
        assert!(correction(a, b, a, 1., 2.).is_none());
    }
    #[test]
    fn cross_time_turn() {
        let input = [
            [1., 2., -1., 1.],
            [1., 2., 0., 1.],
            [1., 2., 1., 1.],
            [1., 2., -2., 1.],
        ];
        let mut out = [[0.; 2]; 4];
        unsafe { trim_fold_steps(4, input.as_ptr(), out.as_mut_ptr()) }
        assert_eq!(&out[..3], &[[1., 1.], [0.5, 2.], [1. / 3., 3.]]);
        assert!(out[3][0].is_nan());
    }
}

// A cylinder's radial offset contributes no normal velocity.
// Plane frames use radius zero. See PrimitiveContact.lean.
fn primitive(row: [f64; 18]) -> [f64; 4] {
    let [ox, oy, oz, a, b, c, x, y, z, i, j, k, l, m, n, u, v, r] = row;
    let axis = [a, b, c];
    let e = [x, y, z];
    let f = cross(axis, e);
    let o = [ox, oy, oz];
    let (normal, base): (V, V) = if r == 0. {
        (axis, std::array::from_fn(|t| o[t] + u * e[t] + v * f[t]))
    } else {
        let (s, h) = u.sin_cos();
        (
            std::array::from_fn(|t| h * e[t] + s * f[t]),
            std::array::from_fn(|t| o[t] + v * axis[t]),
        )
    };
    let [p, q, w]: V = std::array::from_fn(|t| base[t] + r * normal[t]);
    let g = dot(normal, [i, j, k]) + dot(normal, cross([l, m, n], base));
    [p, q, w, g]
}

/// # Safety
/// Row contains 18 aligned doubles, output four disjoint writable doubles.
#[no_mangle]
pub unsafe extern "C" fn trim_primitive_contact(row: *const [f64; 18], out: *mut [f64; 4]) {
    out.write(primitive(*row));
}

#[test]
fn primitive_normal_speed() {
    let mut row = [
        1., 2., 3., 0., 0., 1., 1., 0., 0., 2., 4., 8., 1., 2., 3., 0., 5., 0.,
    ];
    assert_eq!(primitive(row), [1., 7., 3., 13.]);
    row[17] = 2.;
    assert_eq!(primitive(row), [3., 2., 8., 12.]);
}

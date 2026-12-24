//! Basis for Newton corrections in the product of two parameter planes.
//! See PanelAtlas.reflector. Frozen rows enforce source-boundary constraints.
type Point = [f64; 4];

fn section(mut w: Point, frozen: u32, out: &mut [Point; 3]) -> usize {
    if frozen >= 16 || !w.iter().all(|x| x.is_finite()) {
        return 0;
    }
    for (i, x) in w.iter_mut().enumerate() {
        if frozen & (1 << i) != 0 {
            *x = 0.;
        }
    }
    let mut pivot = 0;
    for i in 1..4 {
        if w[i].abs() > w[pivot].abs() {
            pivot = i;
        }
    }
    let scale = w[pivot].abs();
    if scale == 0. {
        return 0;
    }
    w = w.map(|x| x / scale);
    let length = w.iter().map(|x| x * x).sum::<f64>().sqrt();
    w[pivot] += length.copysign(w[pivot]);
    let mass = w.iter().map(|x| x * x).sum::<f64>();
    let mut count = 0;
    for j in 0..4 {
        if j == pivot || frozen & (1 << j) != 0 {
            continue;
        }
        out[count] = w.map(|x| -2. * x * w[j] / mass);
        out[count][j] += 1.;
        count += 1;
    }
    count
}

/// Output the first n free correction directions, or zero at rank loss.
///
/// # Safety
/// The caller supplies an aligned vector of four doubles and a disjoint,
/// writable buffer containing three such vectors.
#[no_mangle]
pub unsafe extern "C" fn trim_section_basis(
    n: *const Point,
    frozen: u32,
    out: *mut [Point; 3],
) -> usize {
    unsafe { section(*n, frozen, &mut *out) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normal_frame_respects_material_constraints() {
        let mut out = [[0.; 4]; 3];
        for mask in 0_u32..16 {
            let n = [-1., 2., -4., 0.5];
            let rank = section(n, mask, &mut out);
            assert_eq!(rank, 3_usize.saturating_sub(mask.count_ones() as usize));
            for (j, v) in out[..rank].iter().enumerate() {
                let dot = |x: Point| (0..4).map(|i| v[i] * x[i]).sum::<f64>();
                assert!(dot(n).abs() < 1e-14);
                for i in 0..4 {
                    if mask & (1 << i) != 0 {
                        assert_eq!(v[i], 0.);
                    }
                }
                for (k, u) in out[..rank].iter().enumerate() {
                    assert!((dot(*u) - if k == j { 1. } else { 0. }).abs() < 1e-14);
                }
            }
        }
    }
    #[test]
    fn rejects_stationary_and_nonfinite_chords() {
        let mut out = [[0.; 4]; 3];
        assert_eq!(section([0., 0., 1., 0.], 4, &mut out), 0);
        assert_eq!(section([f64::NAN; 4], 0, &mut out), 0);
    }
}

// PanelAtlas.contactDet. Resolve velocity in the material tangent basis
// using reciprocal vectors. At a singular source or a vertical time
// graph the caller must choose another chart.
fn orientation([u, v, w, g]: [[f64; 3]; 4]) -> Option<f64> {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let n = cross(u, v);
    let mass = dot(n, n);
    if mass <= f64::EPSILON * dot(u, u) * dot(v, v) || g[2] == 0. {
        return None;
    }
    let a = dot(cross(w, v), n) / mass;
    let b = dot(cross(u, w), n) / mass;
    let det = (g[2] - a * g[0] - b * g[1]) / g[2];
    det.is_finite().then_some(det)
}

/// # Safety
/// The input contains count aligned records of four three-vectors
/// (source tangents, body velocity, contact gradient). Output is a
/// disjoint, writable array of count doubles. Discard it on failure.
#[no_mangle]
pub unsafe extern "C" fn trim_orientations(
    count: usize,
    records: *const [[f64; 3]; 4],
    out: *mut f64,
) -> bool {
    for i in 0..count {
        let Some(d) = orientation(unsafe { *records.add(i) }) else {
            return false;
        };
        unsafe {
            *out.add(i) = d;
        }
    }
    true
}

#[test]
fn oblique_contact_orientation() {
    let u = [2., 0., 0.];
    let v = [1., 3., 0.];
    let w = [0., -6., 0.]; // u - 2v
    assert_eq!(orientation([u, v, w, [4., 1., 1.]]), Some(-1.));
    assert_eq!(orientation([u, v, w, [4., 1., 2.]]), Some(0.));
    assert_eq!(orientation([u, v, w, [4., 1., 4.]]), Some(0.5));
    assert_eq!(orientation([u, v, w, [4., 1., 0.]]), None);
    assert_eq!(orientation([u, u, w, [4., 1., 2.]]), None);
}

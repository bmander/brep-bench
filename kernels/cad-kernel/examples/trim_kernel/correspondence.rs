//! Project a world-space residual onto a regular contact tangent.
//! See ContactCorrespondence.lean. Only a predictor: the caller must
//! solve for the new contact and measure its actual spatial discrepancy.
fn step(row: &[f64; 17]) -> Option<[f64; 2]> {
    if !row.iter().all(|v| v.is_finite()) {
        return None;
    }
    let (i, j, k, a, b) = (row[0], row[1], row[2], row[3], row[4]);
    let pivot = k + i * a + j * b;
    if pivot.abs() <= 64. * f64::EPSILON * (k.abs() + (i * a).abs() + (j * b).abs()) {
        return None;
    }
    let (mut xx, mut xy, mut yy, mut xr, mut yr) = (0., 0., 0., 0., 0.);
    for n in 0..3 {
        let (u, v, t, r) = (row[5 + n], row[8 + n], row[11 + n], row[14 + n]);
        let d = (t + a * u + b * v) / pivot;
        let x = u - i * d;
        let y = v - j * d;
        xx += x * x;
        xy += x * y;
        yy += y * y;
        xr += x * r;
        yr += y * r;
    }
    let det = xx * yy - xy * xy;
    if det <= 64. * f64::EPSILON * xx * yy {
        return None;
    }
    let delta = [(yy * xr - xy * yr) / det, (xx * yr - xy * xr) / det];
    delta.iter().all(|x| x.is_finite()).then_some(delta)
}

/// Rows hold contact gradient (3), shift velocity (2), world derivatives
/// in u, v and time (3 each), and target minus current point (3).
/// A nonfinite pair signals an unresolved predictor.
///
/// # Safety
/// Caller provides aligned disjoint buffers of n rows and n writable pairs.
#[no_mangle]
pub unsafe extern "C" fn trim_contact_correspondence(
    n: usize,
    rows: *const [f64; 17],
    out: *mut [f64; 2],
) {
    for i in 0..n {
        unsafe {
            out.add(i)
                .write(step(&*rows.add(i)).unwrap_or([f64::NAN; 2]))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_plane() {
        // G = t - 2u. F = (u,v,t). Shift = (t/4,0).
        let mut r = [
            -2., 0., 1., 0.25, 0., 1., 0., 0., 0., 1., 0., 0., 0., 1., 1., 3., 2.,
        ];
        assert_eq!(step(&r), Some([0.5, 3.]));
        r[3] = 0.5;
        assert_eq!(step(&r), None);
    }
    #[test]
    fn singular_world_map() {
        let mut r = [0.; 17];
        r[2] = 1.;
        r[5] = 1.;
        r[8] = 2.;
        assert_eq!(step(&r), None);
        r[9] = f64::NAN;
        assert_eq!(step(&r), None);
    }
}

// Coordinate flags are exact bits. The constrained Newton step is along
// the surviving gradient, with zero displacement on the active bounds.
fn boundary(g: f64, grad: [f64; 3], fixed: u8) -> [f64; 3] {
    let free: [f64; 3] = std::array::from_fn(|i| if fixed & (1 << i) == 0 { grad[i] } else { 0. });
    let norm = free.iter().map(|v| v * v).sum::<f64>();
    if g == 0. {
        return [0.; 3];
    }
    if norm == 0. || !norm.is_finite() {
        return [f64::NAN; 3];
    }
    free.map(|v| -g / norm * v)
}

/// # Safety
/// Each input row is a residual and three partials. Caller provides
/// n readable rows, n constraint masks and n disjoint writable triples.
#[no_mangle]
pub unsafe extern "C" fn trim_contact_boundary(
    n: usize,
    rows: *const [f64; 4],
    fixed: *const u8,
    out: *mut [f64; 3],
) {
    for i in 0..n {
        unsafe {
            let [g, a, b, c] = *rows.add(i);
            out.add(i).write(boundary(g, [a, b, c], *fixed.add(i)));
        }
    }
}

#[test]
fn constrained_root_step() {
    assert_eq!(boundary(5., [2., 4., 1.], 2), [-2., 0., -1.]);
    assert_eq!(boundary(5., [2., 4., 1.], 3), [0., 0., -5.]);
    assert!(boundary(1., [0., 4., 0.], 2)[0].is_nan());
}

//! Circle-line contact in the source frame. See RoundContact.recover.
fn root([a, b, d]: [f64; 3], sign: f64) -> Option<[f64; 2]> {
    let scale = a.abs().max(b.abs());
    if !scale.is_finite() || scale == 0.0 {
        return None;
    }
    let (a, b, d) = (a / scale, b / scale, d / scale);
    let norm = a * a + b * b;
    let delta = norm - d * d;
    // Near a double root the derivative sign cannot be trusted.
    if !delta.is_finite() || delta <= 64.0 * f64::EPSILON * norm {
        return None;
    }
    let h = sign * delta.sqrt();
    Some([(d * a - h * b) / norm, (d * b + h * a) / norm])
}

/// Evaluate a single oriented graph. Reject the entire batch if it
/// crosses a chart boundary at any sample.
///
/// # Safety
/// The caller supplies n contiguous aligned rows of three doubles and
/// an exclusive output of n aligned pairs. Discard output on failure.
#[no_mangle]
pub unsafe extern "C" fn trim_circle(
    n: usize,
    sign: i32,
    rows: *const [f64; 3],
    out: *mut [f64; 2],
) -> bool {
    if !matches!(sign, -1 | 1) {
        return false;
    }
    let input = unsafe { std::slice::from_raw_parts(rows, n) };
    let output = unsafe { std::slice::from_raw_parts_mut(out, n) };
    for (&row, dst) in input.iter().zip(output) {
        let Some(pair) = root(row, sign as f64) else {
            return false;
        };
        *dst = pair;
    }
    true
}

// Parameters (x,y) of RoundContact.conic and the local coefficients
// (a,b,d,R*spin_x,R*spin_y). The conic eliminates the moving square
// root boundary. Keep the signed height, including across h = 0.
fn section(
    [x, y]: [f64; 2],
    [a, b, d, p, q]: [f64; 5],
    sign: f64,
    orientation: f64,
) -> Option<[f64; 4]> {
    let n = a * a + b * b;
    if n <= 1e-20 {
        return None;
    }
    let e = (b * p - a * q) / n;
    let delta = (p * p + q * q - d * d) / n - e * e;
    let s = 2. * x * y;
    let c = x * x - delta * y * y - e * s;
    let h = sign * n.sqrt() * (x * x + delta * y * y);
    let norm = orientation * c.hypot(s);
    if norm.abs() <= 1e-10 {
        return None;
    }
    let (c, s, h) = (c / norm, s / norm, h / norm);
    let (l, m, rhs) = (a * c - q * s, b * c + p * s, -s * d);
    let den = l * l + m * m;
    if den <= 1e-16 {
        return None;
    }
    let u = (rhs * l - h * m) / den;
    let v = (rhs * m + h * l) / den;
    ((u * u + v * v - 1.).abs() < 1e-10).then_some([u, v, c, s])
}

/// Return major and minor unit directions in angle-major order.
///
/// # Safety
/// Parameters and frames point to na and nt contiguous aligned rows.
/// Output has na*nt aligned rows and must be exclusive. On failure
/// the caller must discard all rows.
#[no_mangle]
pub unsafe extern "C" fn trim_torus(
    na: usize,
    nt: usize,
    sign: i32,
    orientation: i32,
    parameters: *const [f64; 2],
    frames: *const [f64; 5],
    out: *mut [f64; 4],
) -> bool {
    if !matches!(sign, -1 | 1) || !matches!(orientation, -1 | 1) || nt == 0 {
        return false;
    }
    let Some(len) = na.checked_mul(nt) else {
        return false;
    };
    let uv = unsafe { std::slice::from_raw_parts(parameters, na) };
    let coefficients = unsafe { std::slice::from_raw_parts(frames, nt) };
    let output = unsafe { std::slice::from_raw_parts_mut(out, len) };
    for (&angle, row) in uv.iter().zip(output.chunks_exact_mut(nt)) {
        for (&frame, dst) in coefficients.iter().zip(row) {
            let Some(contact) = section(angle, frame, sign as f64, orientation as f64) else {
                return false;
            };
            *dst = contact;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_orientations_are_scale_invariant() {
        for scale in [1e-200, 1.0, 1e200] {
            for sign in [-1.0, 1.0] {
                let [x, y] = root([3. * scale, -4. * scale, 2. * scale], sign).unwrap();
                assert!((x * x + y * y - 1.).abs() < 1e-14);
                assert!((3. * x - 4. * y - 2.).abs() < 1e-14);
                assert!(sign * (3. * y + 4. * x) > 0.);
            }
        }
    }
    #[test]
    fn reject_rank_loss_or_missing_section() {
        for row in [[0.; 3], [3., 4., 5.], [3., 4., 6.], [f64::NAN, 0., 1.]] {
            assert!(root(row, 1.).is_none());
        }
    }
    #[test]
    fn charts_follow_both_sides_of_a_turn() {
        let frame = [2., 0., 1., 0., 0.];
        for y in [1.9, 2., 2.1] {
            for sign in [-1., 1.] {
                for orientation in [-1., 1.] {
                    let [a, b, c, s] = section([1., y], frame, sign, orientation).unwrap();
                    assert!((a * a + b * b - 1.).abs() < 1e-12);
                    assert!((c * c + s * s - 1.).abs() < 1e-12);
                    assert!((2. * a * c + s).abs() < 1e-12);
                    let h = 2. * b * c * orientation * sign;
                    assert!((h * (1. - 0.25 * y * y)) >= 0.);
                }
            }
        }
        assert!(section([1., 0.], [0.; 5], 1., 1.).is_none());
    }
}

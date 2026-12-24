//! Polar contact coordinates. See ContactSections.circle and .contact.
fn section(phi: f64, beta: f64) -> [f64; 5] {
    let (y, x) = phi.sin_cos();
    let z = beta * y;
    let (s, k) = z.sin_cos();
    let h = if z == 0. { beta } else { beta * (s / z) };
    let f = -x * h;
    [x * k, y * f.hypot(1.), f, h, k]
}

/// # Safety
/// Inputs point to n aligned doubles each. Output is a disjoint writable
/// array of n rows of five doubles.
#[no_mangle]
pub unsafe extern "C" fn trim_polar_section(
    n: usize,
    phi: *const f64,
    beta: *const f64,
    out: *mut [f64; 5],
) {
    for i in 0..n {
        out.add(i).write(section(*phi.add(i), *beta.add(i)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn axial_limit_and_regular_sections() {
        use std::f64::consts::FRAC_PI_2;
        for a in [0., 1e-19, -0.43, FRAC_PI_2, 3.9] {
            for b in [0., 1e-12, 0.2, 1.75] {
                let [c, s, f, h, k] = section(a, b);
                assert!((c * c + s * s - 1.).abs() < 2e-15);
                assert!((c * h + f * k).abs() < 5e-16);
                assert!((c * k - f * h - a.cos() * (1. + f * f)).abs() < 2e-15);
            }
        }
    }
}

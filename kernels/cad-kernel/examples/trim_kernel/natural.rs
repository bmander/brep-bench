//! Choose a longitudinal coordinate from one-sided surface derivatives.
//! The transverse Bernstein vectors are restricted to the trimmed region.
//! For a new coordinate with slopes s_left and s_right, the contact jets
//! agree when right = (s_right / s_left) * left. See ContactCoordinates.lean.

use std::slice;

fn align(grid: &[f64], moments: &[[f64; 3]], out: &mut [f64]) -> bool {
    let n = grid.len();
    if grid.windows(2).any(|w| !w[0].is_finite() || w[1] <= w[0]) || !grid[n - 1].is_finite() {
        return false;
    }
    let mut slope = 1.0;
    out[0] = 0.;
    for i in 1..n {
        if i > 1 {
            let [aa, ab, bb] = moments[i - 2];
            if !(aa + ab + bb).is_finite() {
                return false;
            }
            // Only correct a speed jump if a single scale absorbs most
            // of its squared norm. Preserve geometric creases.
            let jump = aa + bb - 2. * ab;
            if aa > 0. && ab > 0. && jump > 0. && (ab - aa).powi(2) > 0.8 * aa * jump {
                let ratio = ab / aa;
                let next = slope * ratio;
                if (ratio - 1.).abs() > 1e-5 && (0.125..=8.).contains(&next) {
                    slope = next;
                }
            }
        }
        out[i] = out[i - 1] + slope * (grid[i] - grid[i - 1]);
    }
    let factor = (grid[n - 1] - grid[0]) / out[n - 1];
    for x in out.iter_mut() {
        *x = grid[0] + *x * factor;
    }
    out[n - 1] = grid[n - 1];
    out.windows(2).all(|w| w[0] < w[1])
}

// Caller provides n grid values, n-2 moment triples and n output values.
// Output must not alias either input.
#[no_mangle]
unsafe extern "C" fn trim_contact_coordinate(
    n: usize,
    grid: *const f64,
    moments: *const [f64; 3],
    out: *mut f64,
) -> bool {
    if n < 3 || grid.is_null() || moments.is_null() || out.is_null() {
        return false;
    }
    unsafe {
        align(
            slice::from_raw_parts(grid, n),
            slice::from_raw_parts(moments, n - 2),
            slice::from_raw_parts_mut(out, n),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn align_only_velocity() {
        let mut out = [0.; 4];
        assert!(align(
            &[0., 1., 2., 3.],
            &[[1., 2., 4.], [1., 0., 1.]],
            &mut out
        ));
        assert!((out[2] - 1.8).abs() < 1e-14);
        assert!(!align(&[0., 1., 1., 3.], &[[0.; 3]; 2], &mut out));
    }
}

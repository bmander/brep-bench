//! One correction at fixed moving-chart coordinates. See MovingProjection.jet.
//! The pivot sign distinguishes the two lifts bordering the time fold.
fn projected_step([g, p, q, r, a, b]: [f64; 6]) -> [f64; 2] {
    let pivot = r + (p * a + q * b);
    let delta = if pivot.is_finite() && pivot != 0. {
        g / pivot
    } else {
        f64::NAN
    };
    [delta, pivot]
}

/// # Safety
/// Input points to n aligned rows of six doubles. Output is a disjoint
/// writable buffer of n pairs of doubles.
#[no_mangle]
pub unsafe extern "C" fn trim_projected_steps(
    n: usize,
    input: *const [f64; 6],
    out: *mut [f64; 2],
) {
    for i in 0..n {
        out.add(i).write(projected_step(*input.add(i)));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switches_at_a_double_turn() {
        assert_eq!(projected_step([1., 4., 0., 0., -0.5, 1.]), [-0.5, -2.]);
        assert_eq!(projected_step([1., 0., 2., 0., 0., 1.]), [0.5, 2.]);
        assert!(projected_step([1., 3., 2., -5., 1., 1.])[0].is_nan());
    }
}

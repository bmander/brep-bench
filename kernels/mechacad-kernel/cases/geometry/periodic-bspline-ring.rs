{
    let [r, c] = dimensions("quadratic-ring", [3., 10.])?;
    use mechacad_kernel::ops::{Axis, Profile, Segment, revolve};
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let edge = Segment::periodic_quadratic(&[[c + r, r], [c - r, r], [c - r, -r], [c + r, -r]])?;
    revolve(
        &Profile::new(plane, vec![edge])?,
        Axis::Y,
        std::f64::consts::TAU,
    )
}

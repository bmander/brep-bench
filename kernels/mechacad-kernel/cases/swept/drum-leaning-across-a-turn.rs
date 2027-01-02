{
    let [a, w, h, x, y, r, t, tilt, span] =
        dimensions("oblique-turn", [3., 5., 2.5, 5., 1.2, 1., 1.5, 25., 100.])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(plane, &[[a, -h], [a + w, -h], [a + w, h], [a, h]])?;
    let stock = revolve(&blank, Axis::Y, std::f64::consts::TAU)?;
    let (s, c) = tilt.to_radians().sin_cos();
    let pose = Placement::from_plane([x, y, 0.], [s, 0., c], [c, 0., -s])?;
    let tool = pose.cylinder_between(r, -t, t)?;
    let arc = Motion::TurnInterval([0., span.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&arc)),
        Boolean::Cut,
    )
}

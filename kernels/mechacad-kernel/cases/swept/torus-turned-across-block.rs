{
    let [a, w, h, span, start, end, x, tilt, b, r] = dimensions(
        "oblique-ring",
        [8., 4., 1., 60., 140., 140., 5., 25., 2.5, 2.],
    )?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(plane, &[[a, -h], [a + w, -h], [a + w, h], [a, h]])?;
    let stock = revolve(&blank, Axis::Y, span.to_radians())?;
    let (s, c) = tilt.to_radians().sin_cos();
    let pose = Placement::from_plane([x, 0., 0.], [0., s, c], [1., 0., 0.])?;
    let tool = pose.torus(b, r)?;
    let motion = Motion::TurnInterval([-start.to_radians(), end.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

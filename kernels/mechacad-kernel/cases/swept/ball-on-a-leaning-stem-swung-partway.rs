{
    let [a, w, h, span, start, end, x, tilt, r, b, t] = dimensions(
        "oblique-stem",
        [8., 4., 1., 60., 140., 30., 10., 20., 0.8, 0.4, 3.],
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
    let ball = Placement::IDENTITY.sphere(r)?;
    let shaft = Placement::IDENTITY.cylinder(b, t)?;
    let tool = boolean(&ball, &shaft, Boolean::Union)?.placed(pose)?;
    let arc = Motion::TurnInterval([-start.to_radians(), end.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&arc)),
        Boolean::Cut,
    )
}

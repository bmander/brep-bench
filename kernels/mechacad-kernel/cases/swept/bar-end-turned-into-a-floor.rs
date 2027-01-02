{
    let [a, w, h, span, start, end, x, tilt, l, b, t, skew] = dimensions(
        "oblique-rect",
        [8., 4., 1., 60., 140., 140., 10., 20., 3., 2., 3., 5.],
    )?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(plane, &[[a, -h], [a + w, -h], [a + w, h], [a, h]])?;
    let stock = revolve(&blank, Axis::Y, span.to_radians())?;
    let (s, c) = tilt.to_radians().sin_cos();
    let (v, u) = skew.to_radians().sin_cos();
    let frame = Placement::from_plane([x, 0., 0.], [s, 0., c], [c * u, v, -s * u])?;
    let tool = frame.block_between([0., -b, 0.], [l, b, t])?;
    let motion = Motion::TurnInterval([-start.to_radians(), end.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

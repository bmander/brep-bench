{
    let [x, y, h, tilt, a, w, z, l, len] =
        dimensions("lean-core", [10., 10., 4., 30., 1.5, 1., 6., 12., 24.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([-x, -y, 0.], [x, y, h])?;
    let (s, c) = tilt.to_radians().sin_cos();
    let plane = Placement::from_plane([0., 0., h / 2.], [0., -1., 0.], [c, 0., -s])?;
    let section = Profile::polygon(plane, &[[a, -z - l], [a + w, -z - l], [a + w, -z], [a, -z]])?;
    let tool = revolve(&section, Axis::Y, std::f64::consts::TAU)?;
    let d = [0., 0., len];
    boolean(
        &plate,
        Operand::Swept(&tool, Motion::Translate(d)),
        Boolean::Cut,
    )
}

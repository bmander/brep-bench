{
    let [mx, my, h, dx, dy, a, b, r, l, f, z, tilt] = dimensions(
        "trace-round",
        [6., 6., 8., 30., 20., 10., 10., 2., 3., 0.5, 1., 30.],
    )?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([-mx, -my, -h], [dx + mx, dy + my, 0.])?;
    let (s, c) = tilt.to_radians().sin_cos();
    let pose = Placement::from_plane([0., 0., -z], [s, 0., c], [c, 0., -s])?;
    let tool = crate::solid_in::blend_ends(Placement::IDENTITY.cylinder(r, l)?,&[mechacad_kernel::ops::Opening::Bottom],mechacad_kernel::ops::blend::Blend::Round { radius: f })?
        .placed(pose)?;
    let motion = Motion::FollowCubic([[0., 0.], [a, 0.], [dx - b, dy], [dx, dy]]);
    boolean(&stock, Operand::Swept(&tool, motion), Boolean::Cut)
}

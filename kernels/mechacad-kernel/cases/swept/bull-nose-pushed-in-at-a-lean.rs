{
    let [x, y, h, z, length, r, l, f, tilt] =
        dimensions("lean-nose", [8., 8., 8., 4., 8., 2., 3., 0.5, 30.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([-x, -y, -h], [x, y, 0.])?;
    let (s, c) = tilt.to_radians().sin_cos();
    let pose = Placement::from_plane([0., 0., z], [s, 0., c], [c, 0., -s])?;
    let tool = crate::solid_in::blend_ends(Placement::IDENTITY.cylinder(r, l)?,&[mechacad_kernel::ops::Opening::Bottom],mechacad_kernel::ops::blend::Blend::Round { radius: f })?
        .placed(pose)?;
    let motion = Motion::Translate([0., 0., -length]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

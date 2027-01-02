{
    let [x, y, h, z, length, a, b, tilt] =
        dimensions("lean-ring", [8., 8., 8., 4., 8., 3., 1., 35.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([-x, -y, -h], [x, y, 0.])?;
    let (s, c) = tilt.to_radians().sin_cos();
    let pose = Placement::from_plane([0., 0., z], [s, 0., c], [c, 0., -s])?;
    let tool = pose.torus(a, b)?;
    let motion = Motion::Translate([0., 0., -length]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

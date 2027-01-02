{
    let [x, y, h, a, b, c, u, v, z, dx, dy, dz] = dimensions(
        "lean-box",
        [15., 15., 4., 2., 1.5, 1., 2., 1., 8., 46., 14., 28.],
    )?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([-x, -y, 0.], [x, y, h])?;
    // The first two axes determine the third up to the irrelevant
    // sign of the centered interval. The displacement is in tool axes.
    let p = Placement::quaternion([-u, -v, -z], [3, 1, -1, 1])?;
    let tool = p.block_between([-a, -b, -c], [a, b, c])?;
    let d = [dx / 3., dy / 3., dz / 3.];
    boolean(
        &plate,
        Operand::Swept(&tool, Motion::Translate(d)),
        Boolean::Cut,
    )
}

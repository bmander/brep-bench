{
    let [mx, my, h, dx, dy, a, b, x, y, z, top] = dimensions(
        "trace-key",
        [6., 6., 8., 30., 20., 10., 10., 1.5, 0.8, 1.5, 2.5],
    )?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([-mx, -my, -h], [dx + mx, dy + my, 0.])?;
    let tool = Placement::IDENTITY.block_between([-x, -y, -z], [x, y, top])?;
    let path = Motion::FollowCubic([[0., 0.], [a, 0.], [dx - b, dy], [dx, dy]]);
    boolean(&stock, Operand::Swept(&tool, path), Boolean::Cut)
}

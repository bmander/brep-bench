{
    let [mx, my, h, dx, dy, a, b, r] =
        dimensions("trace-ball", [6., 6., 8., 30., 20., 10., 10., 3.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([-mx, -my, -h], [dx + mx, dy + my, 0.])?;
    let tool = Placement::IDENTITY.sphere(r)?;
    let path = Motion::Cubic([[0., 0.], [a, 0.], [dx - b, dy], [dx, dy]]);
    boolean(&stock, Operand::Swept(&tool, path), Boolean::Cut)
}

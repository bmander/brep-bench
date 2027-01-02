{
    let [x, y, h, a, b, c, u, v, w] =
        dimensions("oblique-shadow", [15., 15., 4., 3., 2., 1.5, 4., 3., 12.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([-x, -y, 0.], [x, y, h])?;
    let tool = Placement::IDENTITY
        .at([-u / 2., -v / 2., (h - w) / 2.])?
        .ellipsoid([a, b, c])?;
    let d = [u, v, w];
    boolean(
        &plate,
        Operand::Swept(&tool, Motion::Translate(d)),
        Boolean::Cut,
    )
}

{
    let [x, y, h, start, z, a, b, l, len, slope] =
        dimensions("lean-bar", [20., 5., 4., 6., 6., 1., 1., 8., 8., 0.3])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([0., -y, 0.], [x, y, h])?;
    let frame = Placement::new([start, 0., -z], [0., 1., 0.], [0., 0., 1.])?;
    let bar = frame.extrude(&[[0., -a], [b, 0.], [0., a], [-b, 0.]], l)?;
    let d = [0., len * (1. - slope * slope).sqrt(), len * slope];
    boolean(
        &plate,
        Operand::Swept(&bar, Motion::Translate(d)),
        Boolean::Cut,
    )
}

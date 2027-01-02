{
    let [x, y, h, start, z, r, l, len] =
        dimensions("line-v", [30., 10., 10., 5., 2., 5., 5., 15.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([0., -y, -h], [x, y, 0.])?;
    let pose = Placement::new([start, 0., -z], [1., 0., 0.], [0., 1., 0.])?;
    let tool = pose.frustum(0., r, l)?;
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::Translate([len, 0., 0.])),
        Boolean::Cut,
    )
}

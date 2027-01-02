{
    let [x, y, h, z, r, lo, t, length, slope] =
        dimensions("lean-drum", [20., 5., 4., 5., 2., 6., 8., 8., 0.3])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([0., -y, 0.], [x, y, h])?;
    let pose = Placement::new([0., 0., -z], [0., 1., 0.], [0., 0., 1.])?;
    let tool = pose.cylinder_between(r, lo, lo + t)?;
    let shift = Motion::Translate([length * slope, 0., length * (1. - slope * slope).sqrt()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&shift)),
        Boolean::Cut,
    )
}

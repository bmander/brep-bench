{
    let [x, y, z, r, w] = dimensions("swept-slot", [20., 10., 4., 2., 8.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([0., -y / 2., 0.], [x, y / 2., z])?;
    let p = Placement::new([0., 0., -r - 3.], [0., 1., 0.], [0., 0., 1.])?;
    let tool = p.cylinder_between(r, (x - w) / 2., (x + w) / 2.)?;
    let d = [0., z + 2. * r + 8., 0.];
    boolean(
        &plate,
        Operand::Swept(&tool, Motion::Translate(d)),
        Boolean::Cut,
    )
}

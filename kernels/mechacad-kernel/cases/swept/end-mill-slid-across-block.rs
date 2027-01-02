{
    let [x, y, z, r, t] = dimensions("through-groove", [20., 10., 10., 2., 3.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([0., -y / 2., 0.], [x, y / 2., z])?;
    let tool = Placement::IDENTITY
        .at([-r - 3., 0., 0.])?
        .cylinder_between(r, z - t, z + 5.)?;
    let d = [x + 2. * r + 6., 0., 0.];
    boolean(
        &plate,
        Operand::Swept(&tool, Motion::Translate(d)),
        Boolean::Cut,
    )
}

{
    let [r, h, x, w, y, z, t, p, n] =
        dimensions("screw-box", [5., 20., 2.5, 1., 0.5, 2., 1., 4., 2.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let frame = _input.oriented([1., 2., 2.], [2., -2., 1.])?;
    let rod = frame.cylinder(r, h)?;
    let tool = Placement::IDENTITY.block_between([x, -y, z], [x + w, y, z + t])?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [0., n],
    };
    boolean(&rod, Operand::Swept(&tool, path), Boolean::Cut)
}

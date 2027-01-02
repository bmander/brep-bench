{
    let [r, h, x, y, z, w, p] = dimensions("screw-stop", [5., 20., 4., 8., 1., 8., 6.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let bar = Placement::IDENTITY.block_between([x, -y, -z], [x + w, y, z])?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [-1. / 3., 5. / 3.],
    };
    boolean(&rod, Operand::Swept(&bar, path), Boolean::Cut)
}

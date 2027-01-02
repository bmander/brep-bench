{
    let [r, h, x, y, z, w, p, change] =
        dimensions("screw-accelerated", [5., 20., 4., 8., 1., 8., 6., 0.3])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let bar = Placement::IDENTITY.block_between([x, -y, -z], [x + w, y, z])?;
    let path = Motion::Screw {
        rise: [p, change],
        turns: [-0.25, 3.5],
    };
    boolean(&rod, Operand::Swept(&bar, path), Boolean::Cut)
}

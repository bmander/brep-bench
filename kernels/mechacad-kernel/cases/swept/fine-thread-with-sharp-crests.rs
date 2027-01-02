{
    let [r, h, x, y, z, w, p, entry, exit] =
        dimensions("helical-slot", [5., 20., 4.5, 8., 0.45, 7.5, 1., 0.5, 0.5])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let bar = Placement::IDENTITY.block_between([x, -y, -z], [x + w, y, z])?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [-entry / p, (h + exit) / p],
    };
    boolean(&rod, Operand::Swept(&bar, path), Boolean::Cut)
}

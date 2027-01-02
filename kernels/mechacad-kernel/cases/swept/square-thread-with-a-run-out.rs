{
    let [r, h, x, y, z, w, p, end] = dimensions("screw-runout", [5., 20., 4., 8., 1., 8., 6., 3.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let bar = Placement::IDENTITY.block_between([x, -y, -z], [x + w, y, z])?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [-0.25, 2.5],
    };
    let moves = [path, Motion::Translate([end, 0., 0.])];
    let path = Motion::Sequence(&moves);
    boolean(&rod, Operand::Swept(&bar, path), Boolean::Cut)
}

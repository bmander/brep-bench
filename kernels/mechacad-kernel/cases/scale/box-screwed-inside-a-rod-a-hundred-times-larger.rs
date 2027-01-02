{
    let [r, h, x, w, y, z, t, p, n] = dimensions(
        "screw-box",
        [500., 2000., 250., 100., 50., 200., 100., 400., 2.],
    )?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let frame = _input;
    let rod = frame.cylinder(r, h)?;
    let tool = Placement::IDENTITY.block_between([x, -y, z], [x + w, y, z + t])?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [0., n],
    };
    boolean(&rod, Operand::Swept(&tool, path), Boolean::Cut)
}

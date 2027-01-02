{
    let [r, h, z, b, p, n] = dimensions("screw-ball", [5., 20., 2., 1., 4., 6.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let tool = Placement::new([r, 0., -z], [1., 0., 0.], [0., 1., 0.])?.sphere(b)?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [0., n],
    };
    boolean(
        &rod,
        Operand::Swept(&tool, Motion::InStock(&path)),
        Boolean::Cut,
    )
}

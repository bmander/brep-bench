{
    let [r, h, x, l, p, b] = dimensions("screw-drum", [5., 20., 4., 8., 6., 1.2])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let frame = Placement::new([x, 0., 0.], [0., 1., 0.], [0., 0., 1.])?;
    let tool = frame.cylinder(b, l)?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [-0.25, 3.75],
    };
    boolean(
        &rod,
        Operand::Swept(&tool, Motion::InStock(&path)),
        Boolean::Cut,
    )
}

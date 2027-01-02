{
    let [r, h, c, b, gap] = dimensions("rod-flute", [5., 20., 6., 2., 5.5])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let wheel =
        Placement::new([gap + c, 0., -c - b - 1.], [1., 0., 0.], [0., 0., -1.])?.torus(c, b)?;
    boolean(
        &rod,
        Operand::Swept(
            &wheel,
            Motion::InStock(&Motion::Translate([0., 0., h + 2. * (c + b + 1.)])),
        ),
        Boolean::Cut,
    )
}

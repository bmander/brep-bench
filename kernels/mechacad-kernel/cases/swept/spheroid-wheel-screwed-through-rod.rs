{
    let [r, h, p, a, b, x, z] = dimensions("screw-wheel", [5., 20., 30., 6., 1.5, 10.5, 4.75])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let frame = _input;
    let rod = frame.cylinder(r, h)?;
    let offset = Placement::new([x, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    let axis = [0., p, -std::f64::consts::TAU * z];
    let tool = offset.oriented(axis, [1., 0., 0.])?.ellipsoid([a, a, b])?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [-0.25, 11. / 12.],
    };
    boolean(
        &rod,
        Operand::Swept(&tool, Motion::InStock(&path)),
        Boolean::Cut,
    )
}

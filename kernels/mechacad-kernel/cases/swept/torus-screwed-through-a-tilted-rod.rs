{
    let [r, h, p, a, b, x, z] = dimensions("screw-ring", [5., 20., 30., 6., 2., 11.5, 5.5])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let frame = _input.oriented([1., 2., 2.], [2., -2., 1.])?;
    let rod = frame.cylinder(r, h)?;
    let offset = Placement::new([x, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    let axis = [0., p, -std::f64::consts::TAU * z];
    let tool = offset.oriented(axis, [1., 0., 0.])?.torus(a, b)?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [-0.3, 29. / 30.],
    };
    boolean(
        &rod,
        Operand::Swept(&tool, Motion::InStock(&path)),
        Boolean::Cut,
    )
}

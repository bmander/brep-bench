{
    let [a, b, z, rise, slope, cut] = dimensions("cusp-section", [1., 1., 0.5, 1., 0.1, 1.1])?;
    use mechacad_kernel::{Boolean, boolean, nurbs::Net};
    let mut poles = vec![];
    for (x, z) in [
        (a, z - rise),
        (-a / 3., z + rise),
        (-a / 3., z - rise),
        (a, z + rise),
    ] {
        for y in [0., b] {
            poles.push([x, y, z + y * slope, 1.]);
        }
    }
    let net = Net {
        degrees: [3, 1],
        columns: 2,
        knots: None,
        poles,
    };
    let stock = _input.height_field(0., net.restricted([[11. / 20., 1.], [0., 1.]])?)?;
    boolean(
        &stock,
        _input.half_space([0.; 3], [0., -10. * cut, 10.])?,
        Boolean::Common,
    )
}

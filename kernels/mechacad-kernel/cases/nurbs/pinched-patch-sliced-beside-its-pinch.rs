{
    let [a, b, z, k, d, m] = dimensions("pinch-plane", [1., 1., 0.5, 1., 0.052, 10.])?;
    use mechacad_kernel::{Boolean, boolean, nurbs::Net};
    let controls = [(-1., -1.), (1., -1. / 3.), (-1., 1. / 3.), (1., 1.)];
    let mut poles = vec![];
    for (x, s) in controls {
        for (y, t) in controls {
            poles.push([a * x, b * y, z + k * s * t, 1.])
        }
    }
    let net = Net {
        degrees: [3, 3],
        columns: 4,
        poles,
        knots: None,
    };
    let block = _input.height_field(0., net.restricted([[11. / 20., 1.]; 2])?)?;
    boolean(
        &block,
        _input.half_space([0., d, 0.], [-m, m, 1.])?,
        Boolean::Common,
    )
}

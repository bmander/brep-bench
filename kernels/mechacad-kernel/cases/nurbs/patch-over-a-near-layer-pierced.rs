{
    let [a, b, z, q, d, slope, x, y, u, v] = dimensions(
        "fold-bore",
        [1., 1., 0.8, 0.2, 0.001, 0.1, 0.4, 0.3, 0.3, 0.3],
    )?;
    use mechacad_kernel::{Boolean, boolean, nurbs::Net};
    let heights = [z - d, q + d / 2., z, q - d / 2., z + d];
    let mut poles = vec![];
    for (x, z) in [a, 0., -a / 3., 0., a].into_iter().zip(heights) {
        for y in [0., b] {
            poles.push([x, y, z + y * slope, 1.]);
        }
    }
    let net = Net {
        degrees: [4, 1],
        columns: 2,
        knots: None,
        poles,
    };
    let stock = _input.height_field(0., net.restricted([[13. / 20., 1.], [0., 1.]])?)?;
    let cutter = _input.block_between([x, y, -1.], [x + u, y + v, 3.])?;
    boolean(&stock, &cutter, Boolean::Cut)
}

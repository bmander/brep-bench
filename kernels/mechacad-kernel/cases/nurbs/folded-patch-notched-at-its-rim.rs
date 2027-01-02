{
    let [a, b, z, q, slope, i, x, y] =
        dimensions("fold-notch", [1., 1., 0.8, 0.2, 0.1, 0.05, 0.5, 0.5])?;
    use mechacad_kernel::{Boolean, boolean, nurbs::Net};
    let heights = [z, q, z, q, z];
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
    let cutter = _input.block_between([i, -1., -1.], [x, y, 3.])?;
    boolean(&stock, &cutter, Boolean::Cut)
}

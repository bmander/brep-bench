{
    let [x, y, z, h] = dimensions("curved-boundary", [10., 10., 10., 4.])?;
    let [a, b, c, d] = [[0., 0., z], [x, 0., z], [x, y, z], [0., y, z]];
    _input.fill_coons(
        0.,
        [
            &[a, [x / 2., 0., z + h], b],
            &[b, [x, y / 2., z - h], c],
            &[c, [x / 2., y, z - h], d],
            &[d, [0., y / 2., z + h], a],
        ],
    )
}

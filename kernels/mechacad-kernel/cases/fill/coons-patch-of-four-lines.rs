{
    let [x, y, h, z] = dimensions("coons-bilinear", [10., 10., 5., 10.])?;
    let [a, b, c, d] = [[0., 0., h], [x, 0., h], [x, y, h + z], [0., y, h]];
    _input.fill_coons(0., [&[a, b], &[b, c], &[c, d], &[d, a]])
}

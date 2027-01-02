{
    use mechacad_kernel::nurbs::Net;
    let heights = [
        [3., 5., 6., 5., 4.],
        [5., 9., 11., 8., 5.],
        [6., 12., 15., 10., 6.],
        [4., 10., 18., 9., 5.],
        [5., 8., 9., 7., 4.],
        [2., 4., 5., 4., 3.],
    ];
    let mut data = [0.; 39];
    data[0..9].copy_from_slice(&[3., 4., 4., 5., 4., 5., 5., 5., 5.]);
    for (dst, z) in data[9..].iter_mut().zip(heights.into_iter().flatten()) {
        *dst = z
    }
    let p = dimensions("bspline-graph", data)?;
    let mut poles = vec![];
    for i in 0..6 {
        for j in 0..5 {
            let x = p[..i].iter().sum();
            let y = p[5..5 + j].iter().sum();
            poles.push([x, y, p[9 + i * 5 + j], 1.]);
        }
    }
    let knots = Some([
        vec![0., 0., 0., 0., 2. / 5., 2. / 5., 1., 1., 1., 1.],
        vec![0., 0., 0., 0., 1. / 3., 1., 1., 1., 1.],
    ]);
    _input.height_field(
        0.,
        Net {
            degrees: [3, 3],
            columns: 5,
            knots,
            poles,
        },
    )
}

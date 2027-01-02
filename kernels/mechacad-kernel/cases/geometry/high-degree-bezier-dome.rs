{
    use mechacad_kernel::nurbs::Net;
    let mut data = [0.; 258];
    data[0] = 20.;
    data[1] = 20.;
    for i in 0..16 {
        for j in 0..16 {
            data[2 + 16 * i + j] = 4. + ((3 * i + 5 * j) % 7) as f64
        }
    }
    let p = dimensions("bezier-graph", data)?;
    let mut poles = vec![];
    for i in 0..16 {
        for j in 0..16 {
            poles.push([
                p[0] * i as f64 / 15.,
                p[1] * j as f64 / 15.,
                p[2 + 16 * i + j],
                1.,
            ]);
        }
    }
    _input.height_field(
        0.,
        Net {
            degrees: [15, 15],
            columns: 16,
            knots: None,
            poles,
        },
    )
}

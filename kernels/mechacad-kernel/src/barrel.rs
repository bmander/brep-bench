// Rational circular arc through the two eaves and the crown.
|_input: mechacad_kernel::Placement, across: bool| {
    use mechacad_kernel::nurbs::Net;
    let radius = (span * span + rise * rise) / (2. * rise);
    let offset = radius - rise;
    let mut poles = vec![];
    for u in [-span, span] {
        for [v, z, w] in [
            [-span, eaves, radius / 3.],
            [0., eaves + span * span / offset, offset / 3.],
            [span, eaves, radius / 3.],
        ] {
            poles.push([u, v, z, w]);
        }
    }
    let net = if across {
        let poles = [0, 3, 1, 4, 2, 5].map(|i| {
            let [x, y, z, w] = poles[i];
            [y, x, z, w]
        }).to_vec();
        Net { columns: 2, degrees: [2, 1], knots: None, poles }
    } else {
        Net { columns: 3, degrees: [1, 2], knots: None, poles }
    };
    _input.height_field(0., net)
}

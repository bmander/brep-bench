{
    let [a, b, c, h] = dimensions("eight-cap", [20., 14., 6., 30.])?;
    let lower = [[-a, -a], [a, -a], [a, a], [-a, a]];
    let upper = [
        [c, -b],
        [b, -c],
        [b, c],
        [c, b],
        [-c, b],
        [-b, c],
        [-b, -c],
        [-c, -b],
    ];
    _input.loft_hull(&lower, &upper, [0., h])
}

{
    let [a, b, c, x, y] = dimensions("guide-paired", [9., 1., 4., 12., 0.2])?;
    let u = (a * b).sqrt();
    let v = (a * c).sqrt();
    let rise = 3. * u - v;
    let z = 2. * a - b + (b * c).sqrt();
    let guide = [
        [x, y + rise, 0.],
        [x + 2. * u, y + rise - 2. * u, a - b],
        [x + rise, y, z],
        [x + rise - 2. * v, y + 2. * v, z + a - c],
    ];
    let rails = [[1., 1.], [-1., 1.], [-1., -1.], [1., -1.]]
        .map(|[a, b]| guide.map(|[x, y, z]| [a * x, b * y, z]));
    _input.loft_guides(&rails)
}

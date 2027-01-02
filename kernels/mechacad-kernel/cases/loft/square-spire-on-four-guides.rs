{
    let [a, b, c] = dimensions("guide-spire", [9., 1., 4.])?;
    let u = (a * b).sqrt();
    let v = (a * c).sqrt();
    let x = 3. * (v - u);
    let z = 2. * a - b + (b * c).sqrt();
    let guide = [
        [x, x, 0.],
        [x + 2. * u, x + 2. * u, a - b],
        [2. * v, 2. * v, z],
        [0., 0., z + a - c],
    ];
    let rails = [[1., 1.], [-1., 1.], [-1., -1.], [1., -1.]]
        .map(|[a, b]| guide.map(|[x, y, z]| [a * x, b * y, z]));
    _input.loft_guides(&rails)
}

{
    let [x, r, angle] = dimensions("swung-ball", [1., 2., 120.])?;
    use mechacad_kernel::ops::Motion;
    let ball = _input.at([x, 0., 0.])?.sphere(r)?;
    ball.swept(Motion::Rotate {
        origin: [-x, 0., 0.],
        axis: [0., 0., 1.],
        angle: angle.to_radians(),
    })
}

{
    let [c, r, p, n] = dimensions("screw-sphere", [1.5, 2., 3., 2.])?;
    use mechacad_kernel::ops::Motion;
    let frame = _input.oriented([1., 2., 2.], [2., -2., 1.])?;
    let ball = frame.at([c, 0., 0.])?.sphere(r)?;
    ball.swept(Motion::ScrewAbout {
        axis: [-c, 0.],
        rise: [p, 0.],
        turns: [0., n],
    })
}

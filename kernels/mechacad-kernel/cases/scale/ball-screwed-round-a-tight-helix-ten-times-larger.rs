{
    let [c, r, p, n] = dimensions("screw-sphere", [15., 20., 30., 2.])?;
    use mechacad_kernel::ops::Motion;
    let frame = _input;
    let ball = frame.at([c, 0., 0.])?.sphere(r)?;
    ball.swept(Motion::ScrewAbout {
        axis: [-c, 0.],
        rise: [p, 0.],
        turns: [0., n],
    })
}

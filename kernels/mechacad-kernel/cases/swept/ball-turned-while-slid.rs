{
    let [d, r, span, dx] = dimensions("sliding-turn", [5., 1., 180., 25.])?;
    use mechacad_kernel::ops::Motion;
    let ball = _input.at([d, 0., 0.])?.sphere(r)?;
    ball.swept(Motion::TurnAndSlide {
        pivot: [-d, 0.],
        angle: span.to_radians(),
        slide: [dx, 0.],
    })
}

{
    let [r, a, h, speed] = dimensions("square-planet", [5., 1., 2., 3.])?;
    use mechacad_kernel::ops::Motion;
    let bar = _input
        .at([r, 0., 0.])?
        .block_between([-a, -a, 0.], [a, a, h])?;
    bar.swept(Motion::Planet {
        orbit: r,
        relative_turns: -speed,
    })
}

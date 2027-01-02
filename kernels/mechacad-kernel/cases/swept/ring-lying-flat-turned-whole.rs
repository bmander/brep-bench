{
    let [c, r, d] = dimensions("ring-orbit", [3., 1., 8.])?;
    use mechacad_kernel::ops::Motion;
    let ring = _input.at([d, 0., 0.])?.torus(c, r)?;
    ring.swept(Motion::Rotate {
        origin: [-d, 0., 0.],
        axis: [0., 0., 1.],
        angle: std::f64::consts::TAU,
    })
}

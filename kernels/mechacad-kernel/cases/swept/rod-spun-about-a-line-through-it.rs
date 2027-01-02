{
    let [r, a, b, angle] = dimensions("swung-rod", [0.5, 3., 5., 120.])?;
    use mechacad_kernel::ops::Motion;
    let pose = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let rod = pose.cylinder_between(r, -a, b)?;
    rod.swept(Motion::Rotate {
        origin: [0.; 3],
        axis: [0., 1., 0.],
        angle: angle.to_radians(),
    })
}

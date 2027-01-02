{
    let [r, t, angle] = dimensions("swung-coin", [2., 0.5, 90.])?;
    use mechacad_kernel::ops::Motion;
    let pose = _input
        .at([r, 0., 0.])?
        .in_axes([1., 0., 0.], [0., 0., -1.])?;
    let disc = pose.cylinder(r, t)?;
    disc.swept(Motion::Rotate {
        origin: [-r, 0., 0.],
        axis: [0., -1., 0.],
        angle: angle.to_radians(),
    })
}

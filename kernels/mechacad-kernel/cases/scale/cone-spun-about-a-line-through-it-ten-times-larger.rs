{
    let [tilt, angle, sweep, z, height] = dimensions("swung-cone", [30., 25., 150., 20., 70.])?;
    use mechacad_kernel::ops::Motion;
    let (s, c) = tilt.to_radians().sin_cos();
    let pose = _input.oriented([c, 0., s], [s, 0., -c])?.at([0., 0., -z])?;

    let cone = pose.frustum(0., height * angle.to_radians().tan(), height)?;
    cone.swept(Motion::Rotate {
        origin: [0., 0., z],
        axis: [-c, 0., s],
        angle: sweep.to_radians(),
    })
}

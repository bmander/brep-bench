{
    let [x, z, a, h, tilt, lean, speed, span, r, t] = dimensions(
        "tumble-oblique",
        [3., 2., 2., 7071. / 10000., 30., 20., 0.375, 90., 1., 0.16],
    )?;
    use mechacad_kernel::ops::wire::CompoundRotation;

    let roll = span.to_radians();
    let (s, c) = tilt.to_radians().sin_cos();
    let (u, v) = lean.to_radians().sin_cos();

    CompoundRotation {
        z_axis: [a, 0.],
        x_axis: [h * c, h * s],
        speed,
        travel: [-roll, roll],
    }
    .sweep_ring_about([x, 0., z], r, t, 0., [v, u * c, u * s], _input)
}

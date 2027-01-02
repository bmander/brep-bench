{
    let [x, z, a, u, v, speed, span, r, t] =
        dimensions("tumble-ring", [3., 2., 2., 0.5, 0.5, 0.25, 75., 1., 0.015])?;
    use mechacad_kernel::ops::wire::CompoundRotation;

    let roll = span.to_radians();
    CompoundRotation {
        z_axis: [a, 0.],
        x_axis: [u, v],
        speed,
        travel: [-roll, roll],
    }
    .sweep_ring([x, 0., z], r, t, _input)
}

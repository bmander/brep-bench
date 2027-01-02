{
    let [x, z, a, u, v, speed, span, w] =
        dimensions("tumble-box", [3., 2., 2., 0.5, 0.5, 0.25, 75., 0.6])?;
    use mechacad_kernel::ops::wire::CompoundRotation;

    let roll = span.to_radians();
    CompoundRotation {
        z_axis: [a, 0.],
        x_axis: [u, v],
        speed,
        travel: [-roll, roll],
    }
    .sweep_box([x - w, -w, z - w], [x + w, w, z + w], _input)
}

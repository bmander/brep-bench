{
    let [x, z, a, u, v, speed, span, r, t] = [3., 2., 2., 0.5, 0.5, 0.25, 75f64, 1., 0.5];
    use mechacad_kernel::ops::wire::CompoundRotation;

    let roll = span.to_radians();
    crate::because(
        "the kernel builds a ring's sweep under two turns from one or two open folds of its \
         envelope, and finds none here: the tube is thick for how the ring turns",
        CompoundRotation {
            z_axis: [a, 0.],
            x_axis: [u, v],
            speed,
            travel: [-roll, roll],
        }
        .sweep_ring([x, 0., z], r, t, _input),
    )
}

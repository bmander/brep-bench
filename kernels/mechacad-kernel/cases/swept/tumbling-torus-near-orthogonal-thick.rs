{
    let [x, z, a, h, tilt, lean, speed, span, r, t] =
        [2.02, 1., 2., 0., 1., 89., 1.01, 180., 1., 0.16];
    use mechacad_kernel::ops::wire::CompoundRotation;

    let roll = f64::to_radians(span);
    let (s, c) = f64::to_radians(tilt).sin_cos();
    let (u, v) = f64::to_radians(lean).sin_cos();

    crate::because(
        "the kernel's sweep of a ring under two turns goes no farther than 1.8 rad each way, and \
         this one turns by 180 degrees; nor does its first turn run faster than the second, as it \
         does here",
        CompoundRotation {
            z_axis: [a, 0.],
            x_axis: [h * c, h * s],
            speed,
            travel: [-roll, roll],
        }
        .sweep_ring_about([x, 0., z], r, t, 0., [v, u * c, u * s], _input),
    )
}

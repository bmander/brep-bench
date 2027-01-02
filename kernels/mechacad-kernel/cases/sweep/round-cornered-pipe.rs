{
    let [r, u, v] = dimensions("round-elbow", [3., 30., 30.])?;
    use mechacad_kernel::ops::{CircularPath, sweep_disk};
    let plane = _input.in_axes([0., -1., 0.], [1., 0., 0.])?;
    sweep_disk(
        &CircularPath {
            plane,
            radius: 0.,
            half_tangent: 1.,
            leads: [u, v],
        },
        r,
    )
}

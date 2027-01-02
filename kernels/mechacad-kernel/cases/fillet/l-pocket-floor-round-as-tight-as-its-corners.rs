{
    let [x, a, t, r, z, h] = dimensions("angle-floor", [20., 12., 1., 3., 3., 5.])?;
    use mechacad_kernel::ops::blend::{Region, Run};
    let outline = Run::rounded(&[
        ([-a, -a], t),
        ([a, -a], t),
        ([a, 0.], t),
        ([0., 0.], r),
        ([0., a], t),
        ([-a, a], t),
    ])?;
    crate::solid_in::rim(
        _input,
        &outline,
        [z, z + h],
        Region::Pocket {
            low: [-x, -x],
            high: [x, x],
            floor: 0.,
        },
        [t, 0.],
    )
}

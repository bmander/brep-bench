{
    let [a, b, c, d, e, f, g, j, h, r] =
        dimensions("spline-top", [10., 5., 7., 12., 4., 4., 7., 3., 6., 1.])?;
    use mechacad_kernel::ops::blend::{Blend, Guide, Region};
    crate::solid_in::guide(
        _input,
        &Guide::PeriodicCubic(vec![
            [-a, -b],
            [0., -c],
            [a, -b],
            [d, e],
            [f, g],
            [0., j],
            [-f, g],
            [-d, e],
        ]),
        [0., h],
        Region::Prism,
        Blend::Round { radius: r },
    )
}

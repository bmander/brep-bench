{
    let [x, y, h, gap] = dimensions("paired-rounds", [4., 8., 5., 1e-7])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input;
    crate::solid_in::rails(
        p,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        h,
        &[[x, y], [0., y]],
        Blend::Round {
            radius: (x - gap) / 2.,
        },
    )
}

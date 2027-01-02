{
    let [x, gap, h, r] = dimensions("swallowed-bevel", [10., 0.0001, 5., 1.])?;
    use mechacad_kernel::ops::blend::Blend;
    let round = Blend::Round { radius: r };
    crate::solid_in::rails(
        _input,
        &[[0., 0.], [x, 0.], [x, x - gap], [x - gap, x], [0., x]],
        h,
        &[[x, x - gap], [x - gap, x]],
        round,
    )
}

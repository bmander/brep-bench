{
    let [x, y, h, r] = dimensions("adjacent-rounds", [10., 2., 20., 0.9999])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    crate::solid_in::rails(
        p,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        h,
        &[[x, 0.], [x, y]],
        Blend::Round { radius: r },
    )
}

{
    let [r, y, h] = dimensions("half-round", [2., 6., 10.])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    crate::solid_in::rails(
        p,
        &[[0., 0.], [2. * r, 0.], [2. * r, y], [0., y]],
        h,
        &[[2. * r, y], [0., y]],
        Blend::Round { radius: r },
    )
}

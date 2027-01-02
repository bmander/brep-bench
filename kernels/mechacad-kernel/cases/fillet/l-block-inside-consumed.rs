{
    let [x, a, h] = dimensions("inner-round", [10., 3., 10.])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input
        .at([0., h, 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;
    crate::solid_in::rails(
        p,
        &[[0., 0.], [x, 0.], [x, a], [a, a], [a, x], [0., x]],
        h,
        &[[a, a]],
        Blend::Round { radius: x - a },
    )
}

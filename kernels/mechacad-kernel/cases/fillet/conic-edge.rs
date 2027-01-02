{
    let [x, y, h, r] = dimensions("quadratic-round", [20., 10., 10., 3.])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input
        .at([0., h, 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;
    crate::solid_in::rails(
        p,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        h,
        &[[x, y]],
        Blend::Conic {
            before: r,
            after: r,
            weight: 1.,
        },
    )
}

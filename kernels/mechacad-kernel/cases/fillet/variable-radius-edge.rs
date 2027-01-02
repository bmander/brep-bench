{
    let [x, y, h, a, b] = dimensions("linear-round", [10., 10., 10., 1., 2.])?;
    crate::solid_in::rails(
        _input,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        h,
        &[[x, y]],
        mechacad_kernel::ops::blend::EdgeLaw::Linear([a, b]),
    )
}

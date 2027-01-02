{
    let [x, y, h, a] = dimensions("linear-pinch", [10., 10., 10., 2.])?;
    crate::solid_in::rails(
        _input,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        h,
        &[[x, y]],
        mechacad_kernel::ops::blend::EdgeLaw::Linear([a, 0.]),
    )
}

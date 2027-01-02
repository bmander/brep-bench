{
    let [x, y, u, v, h, a, b] = dimensions("linear-inset", [20., 12., 6., 4., 10., 3., 1.])?;
    crate::solid_in::rails(
        _input
            .at([0., h, 0.])?
            .in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[0., 0.], [x, 0.], [x, v], [u, v], [u, y], [0., y]],
        h,
        &[[u, v]],
        mechacad_kernel::ops::blend::EdgeLaw::Linear([a, b]),
    )
}

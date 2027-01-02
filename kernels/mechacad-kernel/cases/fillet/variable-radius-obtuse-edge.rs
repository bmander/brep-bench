{
    let [u, h, a, b] = dimensions("linear-hex", [3., 10., 1., 4.])?;
    let d = u * 3_f64.sqrt();
    crate::solid_in::rails(
        _input,
        &[
            [2. * u, 0.],
            [u, d],
            [-u, d],
            [-2. * u, 0.],
            [-u, -d],
            [u, -d],
        ],
        h,
        &[[2. * u, 0.]],
        mechacad_kernel::ops::blend::EdgeLaw::Linear([a, b]),
    )
}

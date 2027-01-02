{
    let [a, b, x, y, u, v] = dimensions("miter-frame", [30., 20., 8., 6., 3., 2.])?;
    use mechacad_kernel::ops::{Profile, miter};
    let p = Profile::polygon(
        _input,
        &[[0., v], [u, v], [u, 0.], [x, 0.], [x, y], [0., y]],
    )?;
    miter(
        &p,
        &[[-a, -b, 0.], [a, -b, 0.], [a, b, 0.], [-a, b, 0.]],
        [0., 0., 1.],
        true,
    )
}

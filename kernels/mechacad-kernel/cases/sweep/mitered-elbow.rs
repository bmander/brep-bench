{
    let [r, x, y] = dimensions("miter-square", [5., 40., 40.])?;
    use mechacad_kernel::ops::{Profile, miter};
    let p = Profile::rectangle(_input, [r; 2])?;
    miter(
        &p,
        &[
            [0.; 3],
            [x, 0., 0.],
            [x - y / 2., (y / 2.) * 3_f64.sqrt(), 0.],
        ],
        [0., 0., 1.],
        false,
    )
}

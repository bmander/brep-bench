{
    let [r, x, y, z] = dimensions("miter-pipe", [2., 30., 30., 30.])?;
    use mechacad_kernel::ops::{Profile, miter};
    let p = Profile::disk(_input, r)?;
    miter(
        &p,
        &[[0.; 3], [x, 0., 0.], [x, y, 0.], [x, y, z]],
        [0., 0., 1.],
        false,
    )
}

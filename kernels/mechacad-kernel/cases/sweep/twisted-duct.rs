{
    let [x, y, h] = dimensions("skew-duct", [10., 12., 40.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep_between};
    let f = _input.in_axes([1., 0., 0.], [0., 0., -1.])?;
    let a = Profile::polygon(f, &[[x, x], [-x, x], [-x, -x], [x, -x]])?;
    let b = Profile::polygon(f, &[[0., y], [-y, 0.], [0., -y], [y, 0.]])?;
    sweep_between(&[a], &[b], Path::Line { length: h })
}

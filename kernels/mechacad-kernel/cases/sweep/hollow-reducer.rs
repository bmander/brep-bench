{
    let [r, a, x, b, h] = dimensions("tapered-duct", [12., 10., 6., 4., 40.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep_between};
    let f = _input.in_axes([1., 0., 0.], [0., 0., -1.])?;
    let s = |h| Profile::rectangle(f, [h; 2]);
    sweep_between(&[s(r)?, s(a)?], &[s(x)?, s(b)?], Path::Line { length: h })
}

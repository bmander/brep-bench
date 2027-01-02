{
    let [a, b, t, c] = dimensions("taper-bend", [9., 6., 2., 30.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep_between};
    let f = _input;
    let s = |h| Profile::rectangle(f, [h; 2]);
    sweep_between(
        &[s(a)?, s(a - t)?],
        &[s(b)?, s(b - t)?],
        Path::Arc {
            radius: c,
            angle: std::f64::consts::FRAC_PI_2,
        },
    )
}

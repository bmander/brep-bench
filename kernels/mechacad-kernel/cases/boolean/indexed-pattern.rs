{
    let [r, h, q, c0] = dimensions("drum-pattern", [20., 5., 2., 12.])?;
    use mechacad_kernel::{Boolean, ops};
    let mut disk = _input.cylinder_between(r, -h, 0.)?;
    let cutter = ops::cylinder_between(q, -h - 1., 1.)?;
    for i in 0..6 {
        let (s, c) = (f64::from(i) * std::f64::consts::FRAC_PI_3).sin_cos();
        let tool = _input.locate([c0 * c, c0 * s, 0.], &cutter)?;
        disk = crate::solid_in::combine(&disk, tool, Boolean::Cut)?;
    }
    Ok(disk)
}

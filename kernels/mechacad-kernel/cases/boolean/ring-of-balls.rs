{
    let [r, c0] = dimensions("sphere-pattern", [3., 10.])?;
    use mechacad_kernel::{Boolean, ops};
    let ball = ops::sphere(r)?;
    let locate = |i| {
        let (s, c) = (f64::from(i) * std::f64::consts::FRAC_PI_6).sin_cos();
        _input.locate([c0 * c, c0 * s, 0.], &ball)
    };
    let mut body = crate::solid_in::combine(locate(0)?, locate(1)?, Boolean::Union)?;
    for i in 2..12 {
        body = crate::solid_in::combine(&body, locate(i)?, Boolean::Union)?;
    }
    Ok(body)
}

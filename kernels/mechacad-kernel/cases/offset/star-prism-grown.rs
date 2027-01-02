{
    use crate::solid_in::Parallel as _;
    let [a, b, h, d] = dimensions("stellate-out", [10., 5., 2., 0.5])?;
    use mechacad_kernel::ops::Join;
    let corners: [[_; 3]; 10] = std::array::from_fn(|i| {
        let r = if i % 2 == 0 { a } else { b };
        let (s, c) = (i as f64 * std::f64::consts::PI / 5.).sin_cos();
        [-r * s, r * c, 0.]
    });
    mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &corners,
    }
    .parallel(d, Join::Round)
}

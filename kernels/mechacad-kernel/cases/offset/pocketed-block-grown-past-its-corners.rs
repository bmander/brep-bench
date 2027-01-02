{
    let [x, y, a, b, f, d, h, z] =
        dimensions("rounded-recess", [20., 15., 10., 7., 2., 3., 10., 4.])?;
    let prism = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[[-x, -y, 0.], [x, -y, 0.], [x, y, 0.], [-x, y, 0.]],
    };
    crate::solid_in::pocket(
        prism,
        d,
        Some((&[[-a, -b, f], [a, -b, f], [a, b, f], [-a, b, f]], Some(z))),
    )
}

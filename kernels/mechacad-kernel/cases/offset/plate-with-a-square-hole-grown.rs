{
    let [x, w, h, d] = dimensions("ring-square-out", [10., 3., 2., 1.])?;
    let prism = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[[0., 0., 0.], [x, 0., 0.], [x, x, 0.], [0., x, 0.]],
    };
    crate::solid_in::pocket(
        prism,
        d,
        Some((
            &[
                [w, w, 0.],
                [x - w, w, 0.],
                [x - w, x - w, 0.],
                [w, x - w, 0.],
            ],
            None,
        )),
    )
}

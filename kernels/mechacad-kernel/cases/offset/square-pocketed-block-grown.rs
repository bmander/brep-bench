{
    let [w, h, a, t, d] = dimensions("square-recess", [20., 6., 8., 3., 1.])?;
    let prism = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[[0., 0., 0.], [w, 0., 0.], [w, w, 0.], [0., w, 0.]],
    };
    crate::solid_in::pocket(
        prism,
        d,
        Some((
            &[
                [(w - a) / 2., (w - a) / 2., 0.],
                [(w + a) / 2., (w - a) / 2., 0.],
                [(w + a) / 2., (w + a) / 2., 0.],
                [(w - a) / 2., (w + a) / 2., 0.],
            ],
            Some(t),
        )),
    )
}

{
    use crate::solid_in::Parallel as _;
    let [w, h, d] = dimensions("cross-out", [3., 2., 1.])?;
    use mechacad_kernel::ops::Join;
    let prism = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[
            [w, 0., 0.],
            [2. * w, 0., 0.],
            [2. * w, w, 0.],
            [3. * w, w, 0.],
            [3. * w, 2. * w, 0.],
            [2. * w, 2. * w, 0.],
            [2. * w, 3. * w, 0.],
            [w, 3. * w, 0.],
            [w, 2. * w, 0.],
            [0., 2. * w, 0.],
            [0., w, 0.],
            [w, w, 0.],
        ],
    };
    prism.parallel(d, Join::Round)
}

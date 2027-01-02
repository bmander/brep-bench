{
    use crate::solid_in::Parallel as _;
    let [x, y, w, b, h, d] = dimensions("neck-in", [10., 10., 4., 1., 6., 1.5])?;
    use mechacad_kernel::ops::Join;
    let source = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[
            [0., 0., 0.],
            [x, 0., 0.],
            [x, y / 2. - b, 0.],
            [x + w, y / 2. - b, 0.],
            [x + w, 0., 0.],
            [2. * x + w, 0., 0.],
            [2. * x + w, y, 0.],
            [x + w, y, 0.],
            [x + w, y / 2. + b, 0.],
            [x, y / 2. + b, 0.],
            [x, y, 0.],
            [0., y, 0.],
        ],
    };
    source.parallel(-d, Join::Round)
}

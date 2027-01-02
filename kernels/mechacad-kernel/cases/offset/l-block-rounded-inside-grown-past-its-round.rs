{
    use crate::solid_in::Parallel as _;
    let [x, y, a, b, h, f, d] = dimensions("angle-fillet", [20., 15., 5., 5., 8., 4., 5.])?;
    use mechacad_kernel::ops::Join;
    let prism = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[
            [0., 0., 0.],
            [x, 0., 0.],
            [x, b, 0.],
            [a, b, f],
            [a, y, 0.],
            [0., y, 0.],
        ],
    };
    prism.parallel(d, Join::Round)
}

{
    let [x, y, h, r, t] = dimensions("pierced-open", [10., 10., 10., 3., 1.])?;
    use mechacad_kernel::ops::Opening;
    let source = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[
            [0., 0., 0.],
            [2. * x, 0., 0.],
            [2. * x, 2. * y, 0.],
            [0., 2. * y, 0.],
        ],
    };
    crate::solid_in::drilled_wall(source,[x, y], r, -t, Opening::Bore)
}

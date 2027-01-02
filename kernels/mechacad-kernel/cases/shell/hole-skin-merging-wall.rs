{
    let [x, y, h, r, t, gap] = dimensions("pierced-top", [10., 10., 10., 3., 1., 1.5])?;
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
    crate::solid_in::drilled_wall(source,[2. * x - gap - r, y], r, -t, Opening::Top)
}

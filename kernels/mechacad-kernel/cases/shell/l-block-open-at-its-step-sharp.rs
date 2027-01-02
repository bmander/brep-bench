{
    let [x, y, a, b, h, d] = dimensions("angle-side-wall", [20., 20., 5., 5., 20., -1.])?;
    let source = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[
            [0., 0., 0.],
            [x, 0., 0.],
            [x, y, 0.],
            [x - a, y, 0.],
            [x - a, b, 0.],
            [0., b, 0.],
        ],
    };
    crate::solid_in::side_wall(source,d,&|p,q|p[1]==b&&q[1]==b)
}

{
use crate::solid_in::Wall;
    let [x, y, w, b, h, d] = dimensions("neck-wall", [10., 10., 4., 1., 6., 1.5])?;
    use mechacad_kernel::ops::{Join, Opening};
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
    source.wall(-d, &[Opening::Top], Join::Round)
}

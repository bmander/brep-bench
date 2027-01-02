{
use crate::solid_in::Wall;
    let [x, y, a, b, h, d] = dimensions("angle-box-sharp", [20., 15., 5., 5., 8., 1.])?;
    use mechacad_kernel::ops::{Join, Opening};
    let source = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[
            [0., 0., 0.],
            [x, 0., 0.],
            [x, b, 0.],
            [a, b, 0.],
            [a, y, 0.],
            [0., y, 0.],
        ],
    };
    source.wall(-d, &[Opening::Top], Join::Sharp)
}

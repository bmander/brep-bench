{
use crate::solid_in::Wall;
    let [x, y, h, r] = dimensions("tray", [20., 14., 10., 2.])?;
    use mechacad_kernel::ops::{Join, Opening};
    let source = mechacad_kernel::ops::Prismatic {
        frame: _input,
        height: h,
        corners: &[[0., 0., r], [x, 0., r], [x, y, r], [0., y, r]],
    };
    source.wall(-r, &[Opening::Top], Join::Round)
}

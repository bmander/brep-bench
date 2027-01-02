{
use crate::solid_in::Wall;
    let [x, y, h, t] = dimensions("open-block", [10., 8., 6., 0.001])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .block(x, y, h)?
        .wall(-t, &[Opening::Top], Join::Round)
}

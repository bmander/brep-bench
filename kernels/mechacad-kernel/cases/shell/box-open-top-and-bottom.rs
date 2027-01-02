{
use crate::solid_in::Wall;
    let [x, y, h, t] = dimensions("block-frame", [10., 8., 6., 1.])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .block(x, y, h)?
        .wall(-t, &[Opening::Top, Opening::Bottom], Join::Round)
}

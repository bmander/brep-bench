{
use crate::solid_in::Wall;
    let [r, t, h, d] = dimensions("open-frustum", [6., 3., 4., 2.7])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .frustum(r, t, h)?
        .wall(-d, &[Opening::Top], Join::Round)
}

{
use crate::solid_in::Wall;
    let [r, t, h, d] = dimensions("open-frustum", [7., 1., 8., 2.])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .frustum(r, t, h)?
        .wall(-d, &[Opening::Top], Join::Round)
}

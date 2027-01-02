{
use crate::solid_in::Wall;
    let [r, h, d] = dimensions("cone-open", [6., 8., 1.])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .frustum(r, 0., h)?
        .wall(-d, &[Opening::Bottom], Join::Round)
}

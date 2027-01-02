{
use crate::solid_in::Wall;
    let [r, h, d] = dimensions("capsule-base", [5., 10., 1.])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .at([0., 0., h])?
        .capped_cylinder(r, h)?
        .wall(-d, &[Opening::Bottom], Join::Round)
}

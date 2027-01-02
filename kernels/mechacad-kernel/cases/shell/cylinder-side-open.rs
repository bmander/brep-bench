{
use crate::solid_in::Wall;
    let [r, h, t] = [5., 10., 1.];
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .cylinder(r, h)?
        .wall(-t, &[Opening::Side], Join::Round)
}

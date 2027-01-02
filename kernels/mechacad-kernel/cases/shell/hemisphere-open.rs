{
use crate::solid_in::Wall;
    let [r, t] = dimensions("hemisphere", [5., 1.])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .spherical_slice(r, [-r, 0.])?
        .wall(-t, &[Opening::Top], Join::Round)
}

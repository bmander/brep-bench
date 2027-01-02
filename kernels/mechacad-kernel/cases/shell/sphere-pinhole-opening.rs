{
use crate::solid_in::Wall;
    let [r, z, t] = dimensions("ball-opening", [5., 3.9999, 1.])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .spherical_slice(r, [-r, z])?
        .wall(-t, &[Opening::Top], Join::Round)
}

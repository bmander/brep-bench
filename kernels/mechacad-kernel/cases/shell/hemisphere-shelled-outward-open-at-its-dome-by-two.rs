{
use crate::solid_in::Wall;
    let [r, t] = [5., 2.];
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .spherical_slice(r, [0., r])?
        .wall(t, &[Opening::Side], Join::Round)
}

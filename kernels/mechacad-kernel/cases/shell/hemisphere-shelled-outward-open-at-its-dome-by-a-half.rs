{
use crate::solid_in::Wall;
    let [r, t] = dimensions("reverse-cap", [5., 0.5])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input
        .spherical_slice(r, [0., r])?
        .wall(t, &[Opening::Side], Join::Round)
}

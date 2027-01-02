{
use crate::solid_in::Wall;
    let [b, r, q, h, d] = dimensions("pierced-taper", [3.1, 18.6, 9.3, 12.4, 3.1])?;
    use mechacad_kernel::ops::{Axis, Join, Opening, Profile, revolve};
    let section = Profile::polygon(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[b, 0.], [r, 0.], [q, h], [b, h]],
    )?;
    revolve(&section, Axis::Y, std::f64::consts::TAU)?.wall(-d, &[Opening::Top], Join::Round)
}

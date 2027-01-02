{
    use crate::solid_in::Wall;
    use mechacad_kernel::ops::{Join, Opening};
    let [r, h, t] = parameters("cut-ball", [("radius", 5.), ("height", 8.), ("thickness", 1.)])?;
    _input.spherical_slice(r, [-r, h - r])?.wall(-t, &[Opening::Top], Join::Round)
}

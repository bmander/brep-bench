{
use crate::solid_in::Wall;
    let [c, r, t] = dimensions("ring-wall", [6., 2., 0.5])?;
    use mechacad_kernel::ops::Join;
    _input.torus(c, r)?.wall(-t, &[], Join::Round)
}

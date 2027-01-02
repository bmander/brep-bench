{
use crate::solid_in::Wall;
    let [r, t] = dimensions("ball-wall", [5., 1.])?;
    use mechacad_kernel::ops::Join;
    _input.sphere(r)?.wall(-t, &[], Join::Round)
}

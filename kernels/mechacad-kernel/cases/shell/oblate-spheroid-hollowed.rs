{
use crate::solid_in::Wall;
    let [a, b, d] = [6., 3., 1.];
    use mechacad_kernel::ops::Join;
    _input.ellipsoid([a, a, b])?.wall(-d, &[], Join::Round)
}

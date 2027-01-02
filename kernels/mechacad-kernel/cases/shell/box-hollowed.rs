{
use crate::solid_in::Wall;
    let [x, y, h, t] = dimensions("hollow-block", [10., 8., 6., 1.])?;
    use mechacad_kernel::ops::Join;
    _input.block(x, y, h)?.wall(-t, &[], Join::Round)
}

{
use crate::solid_in::Wall;
    let [x, y, h, t] = dimensions("single-wall", [10., 8., 6., 1.])?;
    use mechacad_kernel::ops::{Join, Opening};
    _input.block(x, y, h)?.wall(-t,
        &[
            Opening::Left,
            Opening::Right,
            Opening::Front,
            Opening::Back,
            Opening::Top,
        ],
        Join::Round,
    )
}

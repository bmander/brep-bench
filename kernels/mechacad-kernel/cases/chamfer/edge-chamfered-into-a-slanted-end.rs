{
    let [x, y, h, slew, lean, c] = dimensions("bevel-to-slant", [40., 20., 12., 20., 15., 3.])?;
    use mechacad_kernel::{Boolean, ops::blend::Blend};
    let [ty, tz] = [slew, lean].map(|a| a.to_radians().tan());
    let beyond = _input.half_space([x, 0., 0.], [-1., -ty, -tz])?;
    let block = crate::solid_in::combine(&_input.block(x + 1., y, h)?, beyond, Boolean::Cut)?;
    let part = crate::solid_in::model(block)?;
    let edge = crate::pick::corner(&part, ([0., 1., 0.], 0.), ([0., 0., 1.], h));
    part.chamfer_edges(edge, Blend::Distances { before: c, after: c })
}

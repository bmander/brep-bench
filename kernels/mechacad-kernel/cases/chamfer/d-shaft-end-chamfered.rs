{
    let [r, l, flat, c] = dimensions("d-shaft-bevel", [10., 30., 7., 2.])?;
    use mechacad_kernel::{Boolean, ops::blend::Blend};
    let shaft = _input.cylinder(r, l)?;
    let side = _input.block_between([-r - 1., flat, -1.], [r + 1., r + 1., l + 1.])?;
    let shaft = crate::solid_in::combine(&shaft, &side, Boolean::Cut)?;
    let part = crate::solid_in::model(shaft)?;
    let end = crate::pick::rim(&part, [0., 0., 1.], l);
    part.chamfer_edges(end, Blend::Distances { before: c, after: c })
}

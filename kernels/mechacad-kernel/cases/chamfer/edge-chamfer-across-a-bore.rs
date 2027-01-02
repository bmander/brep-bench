{
    let [x, y, h, v, r, c] = dimensions("bevel-over-bore", [40., 30., 20., 6., 4., 5.])?;
    use mechacad_kernel::{Boolean, ops::blend::Blend};
    let block = _input.block(x, y, h)?;
    let bore = _input.at([x / 2., v, 0.])?.cylinder_between(r, -1., h + 1.)?;
    let block = crate::solid_in::combine(&block, &bore, Boolean::Cut)?;
    let part = crate::solid_in::model(block)?;
    let edge = crate::pick::corner(&part, ([0., 1., 0.], 0.), ([0., 0., 1.], h));
    part.chamfer_edges(edge, Blend::Distances { before: c, after: c })
}

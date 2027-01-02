{
    let [long, tall, wide, r, h, c] = dimensions("l-plate-bevel", [60., 40., 20., 5., 12., 2.])?;
    use mechacad_kernel::ops::{blend::Blend, extrude};
    let plate = extrude(&crate::stock::rounded_l(_input, [long, tall, wide, r])?, [0., 0., h])?;
    let part = crate::solid_in::model(plate)?;
    let rim = crate::pick::rim(&part, [0., 0., 1.], h);
    part.chamfer_edges(rim, Blend::Distances { before: c, after: c })
}

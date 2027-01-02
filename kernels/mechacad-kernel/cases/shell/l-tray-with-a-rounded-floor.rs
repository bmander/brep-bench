{
    let [long, tall, wide, r, h, radius, t] = dimensions("l-tray", [60., 40., 20., 5., 20., 4., 2.])?;
    use crate::solid_in::Wall;
    use mechacad_kernel::ops::{Join, Opening, blend::Blend, extrude};
    let block = extrude(&crate::stock::rounded_l(_input, [long, tall, wide, r])?, [0., 0., h])?;
    let part = crate::solid_in::model(block)?;
    let rim = crate::pick::rim(&part, [0., 0., 1.], 0.);
    part.fillet_edges(rim, Blend::Round { radius })?.wall(-t, &[Opening::Top], Join::Round)
}

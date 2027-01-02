{
    let [a, b, r, h, lean, c] = dimensions("pocket-floor-round", [10., 5., 5., 12., 5., 2.])?;
    use mechacad_kernel::{Boolean, ops::{Profile, blend::Blend, extrude_drafted}};
    let block = _input.block_between([-30., -25., 0.], [30., 25., 20.])?;
    // The walls lean out as they rise.
    let floor = Profile::rounded_rectangle(_input.at([0., 0., 20. - h])?, [a, b], r)?;
    let tool = extrude_drafted(&floor, &[], h + 1., -lean.to_radians())?;
    let block = crate::solid_in::combine(&block, &tool, Boolean::Cut)?;
    let part = crate::solid_in::model(block)?;
    part.fillet_edges(crate::pick::rim(&part, [0., 0., 1.], 8.), Blend::Round { radius: c })
}

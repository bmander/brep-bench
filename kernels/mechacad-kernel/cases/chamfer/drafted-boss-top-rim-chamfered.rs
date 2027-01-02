{
    let [a, b, r, h, lean, c] = dimensions("boss-rim-bevel", [10., 5., 5., 12., 5., 1.5])?;
    use mechacad_kernel::ops::blend::Blend;
    let part = crate::solid_in::model(crate::stock::drafted_boss(_input, [a, b, r, h, lean])?)?;
    let rim = crate::pick::rim(&part, [0., 0., 1.], 5. + h);
    part.chamfer_edges(rim, Blend::Distances { before: c, after: c })
}

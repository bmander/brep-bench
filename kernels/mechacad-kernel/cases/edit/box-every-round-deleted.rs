{
    let [x, y, h, t] = dimensions("block-unround", [20., 16., 12., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, EdgeSet};
    let stock = {let part=crate::solid_in::model(_input.block(x, y, h)?)?; part.fillet_edges(EdgeSet::new(part.edges()).corner(Corner::Rolling),Blend::Round { radius: t })}?;
    crate::solid_in::delete_faces(stock, |part| mechacad_kernel::FaceSet::curved(part))
}

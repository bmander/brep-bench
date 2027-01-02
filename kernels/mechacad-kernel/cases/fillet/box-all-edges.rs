{
    let [x, y, h, t] = dimensions("block-round", [10., 10., 10., 1.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, Edges};
    let solid = _input.block(x, y, h)?;
    let part = crate::solid_in::model(solid)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::by_plane(&part, Edges::All, Corner::Rolling)?,
        Blend::Round { radius: t },
    )
}

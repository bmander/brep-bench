{
    let [x, y, r] = dimensions("plate-round", [40., 30., 3.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, Edges};
    let solid = _input.block(x, y, 2. * r)?;
    let part = crate::solid_in::model(solid)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::by_plane(&part, Edges::All, Corner::Rolling)?,
        Blend::Round { radius: r },
    )
}

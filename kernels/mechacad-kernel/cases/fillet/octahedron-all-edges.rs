{
    let [extent, d] = dimensions("octa-round", [10., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, Edges};
    let solid = include!("../../src/octahedron.rs");
    let part = crate::solid_in::model(solid)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::by_plane(&part, Edges::All, Corner::Rolling)?,
        Blend::Round { radius: d },
    )
}

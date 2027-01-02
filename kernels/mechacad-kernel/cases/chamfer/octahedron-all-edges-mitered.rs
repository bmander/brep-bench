{
    let [extent, d] = dimensions("octa-miter", [10., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, Edges};
    let poly = include!("../../src/octahedron.rs");
    let part = crate::solid_in::model(poly)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::by_plane(&part, Edges::All, Corner::Miter)?,
        Blend::EqualSquared {
            square: 1.5 * d * d,
        },
    )
}

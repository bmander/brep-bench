{
    let [a, d] = dimensions("cube-miter", [10., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, Edges};
    let poly = _input.block(a, a, a)?;
    let part = crate::solid_in::model(poly)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::by_plane(&part, Edges::All, Corner::Miter)?,
        Blend::Distances {
            before: d,
            after: d,
        },
    )
}

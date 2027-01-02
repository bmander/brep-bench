{
    let [x, y, h, d, z] = dimensions("box-taper-cap", [20., 10., 6., 1., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, Edges};
    let poly = _input.block(x, y, h)?;
    let part = crate::solid_in::model(poly)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::by_plane(&part, Edges::Around([0., 0., 1.]), Corner::Miter)?,
        Blend::Distances {
            before: d,
            after: z,
        },
    )
}

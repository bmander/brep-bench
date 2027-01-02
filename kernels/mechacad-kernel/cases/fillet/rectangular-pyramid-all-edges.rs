{
    let [a, b, h, r] = dimensions("pyramid-round", [10., 6., 12., 1.5])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, Edges};
    let solid = _input.convex_polyhedron(
        &[
            [-a, -b, 0.],
            [a, -b, 0.],
            [a, b, 0.],
            [-a, b, 0.],
            [0., 0., h],
        ],
        &[
            &[0, 3, 2, 1],
            &[0, 1, 4],
            &[1, 2, 4],
            &[2, 3, 4],
            &[3, 0, 4],
        ],
    )?;
    let part = crate::solid_in::model(solid)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::by_plane(&part, Edges::All, Corner::Rolling)?,
        Blend::Round { radius: r },
    )
}

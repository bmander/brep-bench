{
    let [a, b, c, d, e, f, g, j, h, r] =
        dimensions("spline-bevel", [10., 5., 7., 12., 4., 4., 7., 3., 6., 1.])?;
    use mechacad_kernel::ops::blend::{Blend, Guide, Region};
    let path = &Guide::PeriodicCubic(vec![
        [-a, -b],
        [0., -c],
        [a, -b],
        [d, e],
        [f, g],
        [0., j],
        [-f, g],
        [-d, e],
    ]);
    let area = Region::Prism;
    let end = if matches!(area, mechacad_kernel::ops::blend::Region::Raised { .. }) {
        mechacad_kernel::ops::Opening::Bottom
    } else {
        mechacad_kernel::ops::Opening::Top
    };
    let part = crate::solid_in::model(path.extrude(_input, [0., h], area)?)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::end_wires(&part, &[end])?,
        Blend::Distances {
            before: r,
            after: r,
        },
    )
}

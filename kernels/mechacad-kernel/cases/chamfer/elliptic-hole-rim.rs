{
    let [a, b, x, y, h, t] = dimensions("hole-outline-bevel", [6., 3., 15., 10., 4., 1.])?;
    use mechacad_kernel::ops::blend::{Blend, Guide, Region};
    let path = &Guide::Ellipse([a, b]);
    let area = Region::Through {
        low: [-x, -y],
        high: [x, y],
    };
    let end = if matches!(area, mechacad_kernel::ops::blend::Region::Raised { .. }) {
        mechacad_kernel::ops::Opening::Bottom
    } else {
        mechacad_kernel::ops::Opening::Top
    };
    let part = crate::solid_in::model(path.extrude(_input, [0., h], area)?)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::end_wires(&part, &[end])?,
        Blend::Distances {
            before: t,
            after: t,
        },
    )
}

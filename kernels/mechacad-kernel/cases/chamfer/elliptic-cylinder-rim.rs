{
    let [a, b, h, t] = dimensions("outside-outline-bevel", [10., 6., 8., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Guide, Region};
    let path = &Guide::Ellipse([a, b]);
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
            before: t,
            after: t,
        },
    )
}

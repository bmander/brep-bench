{
    let [x, y, t, a, e, h, r, d] =
        dimensions("breakout-post", [100., 100., 20., 15., 5., 40., 6., 1.5])?;
    use mechacad_kernel::{Boolean, boolean};
    let base = _input.at([x / 2. - e, 0., 0.])?;
    let plate = base.block_between([e - x, -y / 2., 0.], [e, y / 2., t])?;
    let post = base.cylinder(a, h)?;
    let joined = boolean(&plate, &post, Boolean::Union)?;

    let stock = base.revolve_section(
        &[[0., 0.], [r, 0.], [r, t], [r, h], [0., h]].map(mechacad_kernel::ops::blend::Element::Point),
    )?;
    let sharp = boolean(&joined, &stock, Boolean::Cut)?;
    let part = crate::solid_in::model(sharp)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::extreme_circles(
            &part,
            r,
            &[mechacad_kernel::ops::Opening::Top, mechacad_kernel::ops::Opening::Bottom],
        )?,
        mechacad_kernel::ops::blend::Blend::Distances {
            before: d,
            after: d,
        },
    )
}

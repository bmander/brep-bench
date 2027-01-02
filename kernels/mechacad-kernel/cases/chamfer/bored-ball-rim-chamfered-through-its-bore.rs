{
    let [r, q, d] = dimensions("bore-through-bevel", [5., 2., 1.])?;
    use mechacad_kernel::ops::blend::{Blend, Element::Sphere};
    let h = ((r - q) * (r + q)).sqrt();

    let part = crate::solid_in::model(
        _input.revolve_section(&[Sphere {
            center: 0.,
            radius: r,
            low: -h,
            high: h,
        }])?,
    )?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_arc_end(&part, mechacad_kernel::ops::Opening::Top)?,
        Blend::Distances {
            before: d,
            after: 2. * h,
        },
    )
}

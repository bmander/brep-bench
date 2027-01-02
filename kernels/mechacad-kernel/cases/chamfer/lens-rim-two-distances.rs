{
    let [r, z, d, t] = dimensions("lens-bevel", [5., 3., 1., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Element::Sphere};

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Sphere {
                center: z,
                radius: r,
                low: z - r,
                high: 0.,
            },
            Sphere {
                center: -z,
                radius: r,
                low: 0.,
                high: r - z,
            },
        ])?,
    )?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_arc_end(&part, mechacad_kernel::ops::Opening::Top)?,
        Blend::Distances {
            before: d,
            after: t,
        },
    )
}

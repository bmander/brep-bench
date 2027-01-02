{
    let [r, z, d, t] = dimensions("ball-sector-bevel", [5., 3., 1., 2.])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Element::{Point, Sphere},
    };

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Point([0., 0.]),
            Sphere {
                center: 0.,
                radius: r,
                low: z,
                high: r,
            },
        ])?,
    )?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_arc_end(&part, mechacad_kernel::ops::Opening::Bottom)?,
        Blend::Distances {
            before: t,
            after: d,
        },
    )
}

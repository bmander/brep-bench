{
    let [r, z, d] = dimensions("zone-center", [5., 3., 1.])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Element::{Point, Sphere},
    };

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Sphere {
                center: 0.,
                radius: r,
                low: -r,
                high: z,
            },
            Point([0., z]),
        ])?,
    )?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_arc_end(&part, mechacad_kernel::ops::Opening::Top)?,
        Blend::Distances {
            before: d,
            after: ((r - z) * (r + z)).sqrt(),
        },
    )
}

{
    let [r, z, a, d, angle] = dimensions("cone-rim", [5., 3., 2., 1., 45.])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Element::{Point, Sphere},
    };

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Point([0., 0.]),
            Point([a, 0.]),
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
        Blend::DistanceAngle {
            distance: d,
            angle: angle.to_radians(),
        },
    )
}

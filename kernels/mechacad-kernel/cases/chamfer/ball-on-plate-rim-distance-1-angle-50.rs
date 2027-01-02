{
    let [r, a, h, d, angle] = dimensions("post-rim", [5., 8., 6., 1., 50.])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Element::{Point, Sphere},
    };

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Point([0., -h]),
            Point([a, -h]),
            Point([a, 0.]),
            Sphere {
                center: 0.,
                radius: r,
                low: 0.,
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

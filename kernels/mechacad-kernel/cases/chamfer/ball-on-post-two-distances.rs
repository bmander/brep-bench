{
    let [r, q, h, d, t] = dimensions("ball-stem-bevel", [5., 3., 10., 1., 2.])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Element::{Point, Sphere},
    };

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Point([0., 0.]),
            Point([q, 0.]),
            Sphere {
                center: h,
                radius: r,
                low: h - ((r - q) * (r + q)).sqrt(),
                high: h + r,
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

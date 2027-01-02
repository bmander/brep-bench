{
    use mechacad_kernel::ops::blend::{Blend, Element};
    let [r, alpha, d, theta] = parameters(
        "sector-angle",
        [
            ("radius", 5.),
            ("half_angle", 36.86989764584402),
            ("distance", 2.),
            ("angle", 45.),
        ],
    )?;
    if !(r > 0. && r <= 100. && alpha > 0. && alpha < 90. && d > 0. && d < r) {
        return Err(Refusal::InvalidInput);
    }

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Element::Point([0., 0.]),
            Element::polar_cap(r, alpha.to_radians())?,
        ])?,
    )?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_arc_end(&part, mechacad_kernel::ops::Opening::Bottom)?,
        Blend::DistanceAngle {
            distance: d,
            angle: theta.to_radians(),
        },
    )
}

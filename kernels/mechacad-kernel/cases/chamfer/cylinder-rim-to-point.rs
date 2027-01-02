{
    let [r, h, d] = dimensions("conical-end", [5., 10., 5.])?;
    use mechacad_kernel::ops::blend::{Blend, Element::Point};

    let part = crate::solid_in::model(
        _input.revolve_section(&[
            Point([0., 0.]),
            Point([r, 0.]),
            Point([r, h]),
            Point([0., h]),
        ])?,
    )?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_circle(&part, [r, h]),
        Blend::Distances {
            before: d,
            after: r,
        },
    )
}

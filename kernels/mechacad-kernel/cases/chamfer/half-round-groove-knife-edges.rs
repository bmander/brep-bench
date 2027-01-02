{
    let [r, h, w, d] = dimensions("groove-chord", [5., 30., 10., 3.])?;
    use mechacad_kernel::ops::{Profile, blend::Blend, extrude};
    let plane = _input
        .at([0., w, 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blend = Blend::Distances {
        before: d,
        after: d,
    };
    let stock = extrude(
        &Profile::new(
            plane,
            vec![
                mechacad_kernel::ops::Segment::line([0., 0.], [2. * r, 0.]),
                mechacad_kernel::ops::Segment::line([2. * r, 0.], [2. * r, h]),
                mechacad_kernel::ops::Segment::circular_arc([r, h], [2. * r, h], -std::f64::consts::PI)?,
                mechacad_kernel::ops::Segment::line([0., h], [0., 0.]),
            ],
        )?,
        [0., 0., w],
    )?;
    let part = crate::solid_in::model(stock)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::through(&part, &[[0., h], [2. * r, h]])?,
        blend,
    )
}

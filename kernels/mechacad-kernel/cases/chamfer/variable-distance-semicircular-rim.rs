{
    let [r, h, a, b] = dimensions("vary-bevel", [5., 6., 1., 2.])?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    let path = Profile::new(
        _input.in_axes([0., -1., 0.], [1., 0., 0.])?,
        vec![
            Segment::line([-r, 0.], [r, 0.]),
            Segment::circular_arc([0., 0.], [r, 0.], std::f64::consts::PI)?,
        ],
    )?;
    let part = crate::solid_in::model(extrude(&path, [0., 0., h])?)?;
    part.chamfer_edges(
        crate::solid_in::upper_arc(&part, h),
        // The end with the lower coordinate comes first.
        mechacad_kernel::ops::blend::EdgeLaw::BevelEnds([[b, b], [a, a]]),
    )
}

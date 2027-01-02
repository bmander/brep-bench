{
    let [w, rise, t, q] = dimensions("clevis", [12., 22., 6., 5.])?;
    use mechacad_kernel::{Boolean::{Cut, Union}, ops::{Profile, Segment, extrude}};
    let mut part = _input.block_between([-20., -w, 0.], [20., w, 8.])?;
    for x in [-12., 6.] {
        // Drawn in y and z, extruded along x.
        let side = _input.at([x, 0., 0.])?.oriented([1., 0., 0.], [0., 1., 0.])?;
        let ear = Profile::new(side, vec![
            Segment::line([-w, 8.], [w, 8.]),
            Segment::line([w, 8.], [w, 8. + rise]),
            Segment::circular_arc([0., 8. + rise], [w, 8. + rise], std::f64::consts::PI)?,
            Segment::line([-w, 8. + rise], [-w, 8.]),
        ])?;
        part = crate::solid_in::combine(&part, &extrude(&ear, [0., 0., t])?, Union)?;
    }
    let pin = _input.at([0., 0., 8. + rise])?.oriented([1., 0., 0.], [0., 1., 0.])?;
    crate::solid_in::combine(&part, &pin.cylinder_between(q, -13., 7. + t)?, Cut)
}

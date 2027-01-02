{
    let [x, y, h, r] = dimensions("strip-notch", [20., 10., 10., 3.])?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    let profile = Profile::new(
        _input,
        vec![
            Segment::line([0., 0.], [x / 2. - r, 0.]),
            Segment::circular_arc([x / 2., 0.], [x / 2. - r, 0.], -std::f64::consts::PI)?,
            Segment::line([x / 2. + r, 0.], [x, 0.]),
            Segment::line([x, 0.], [x, y]),
            Segment::line([x, y], [0., y]),
            Segment::line([0., y], [0., 0.]),
        ],
    )?;
    let stock = extrude(&profile, [0., 0., h])?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, _, straight| !straight)
    })
}

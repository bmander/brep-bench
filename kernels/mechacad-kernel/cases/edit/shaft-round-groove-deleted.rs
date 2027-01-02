{
    let [r, h, t, z] = dimensions("restore-round-groove", [5., 20., 1.5, 10.])?;
    use mechacad_kernel::ops::{Axis, Profile, Segment, revolve};
    let profile = Profile::new(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        vec![
            Segment::line([0., 0.], [r, 0.]),
            Segment::line([r, 0.], [r, z - t]),
            Segment::circular_arc([r, z], [r, z - t], -std::f64::consts::PI)?,
            Segment::line([r, z + t], [r, h]),
            Segment::line([r, h], [0., h]),
            Segment::line([0., h], [0., 0.]),
        ],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, _, straight| !straight)
    })
}

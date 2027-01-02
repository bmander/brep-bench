{
    let [x, y, h, a, b, d] = dimensions("shift-step", [40., 30., 20., 15., 10., 10.])?;
    use mechacad_kernel::ops::{Profile, extrude};
    let profile = Profile::polygon(
        _input
            .at([0., h, 0.])?
            .in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[0., 0.], [x, 0.], [x, b], [a, b], [a, y], [0., y]],
    )?;
    let stock = extrude(&profile, [0., 0., h])?;
    crate::solid_in::move_faces(
        stock,
        |part| mechacad_kernel::FaceSet::on_section(part, |u, v, _| u[0] == a && v[0] == a),
        mechacad_kernel::ops::FaceMove::Translate([d, 0.]),
    )
}

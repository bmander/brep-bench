{
    let [x, y, h, r, t] = dimensions("lift-rounded", [30., 10., 40., 3., 6.])?;
    use mechacad_kernel::ops::blend::Blend;
    use mechacad_kernel::ops::{Profile, extrude};
    let profile = Profile::blended(
        _input.in_axes([0., 1., 0.], [0., 0., 1.])?,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        &[(2, Blend::Round { radius: r })],
    )?;
    let stock = extrude(&profile, [0., 0., h])?;
    crate::solid_in::move_faces(
        stock,
        |part| mechacad_kernel::FaceSet::on_section(part, |_, b, _| b[1] == y),
        mechacad_kernel::ops::FaceMove::Translate([0., t]),
    )
}

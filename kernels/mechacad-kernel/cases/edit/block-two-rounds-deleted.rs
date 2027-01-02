{
    let [x, y, h, t] = dimensions("block-restore-two", [10., 10., 20., 2.])?;
    use mechacad_kernel::ops::blend::Blend;
    use mechacad_kernel::ops::{Profile, extrude};
    let profile = Profile::blended(
        _input.in_axes([0., 1., 0.], [0., 0., 1.])?,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        &[
            (2, Blend::Round { radius: t }),
            (3, Blend::Round { radius: t }),
        ],
    )?;
    let stock = extrude(&profile, [0., 0., h])?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, _, straight| !straight)
    })
}

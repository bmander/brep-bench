{
    let [r, h, t] = dimensions("restore-drum-two", [6., 10., 2.])?;
    use mechacad_kernel::ops::blend::Blend;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::blended(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[0., 0.], [r, 0.], [r, h], [0., h]],
        &[
            (1, Blend::Round { radius: t }),
            (2, Blend::Round { radius: t }),
        ],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, _, straight| !straight)
    })
}

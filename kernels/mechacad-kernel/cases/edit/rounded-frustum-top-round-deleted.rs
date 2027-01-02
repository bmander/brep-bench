{
    let [r, q, h, f] = dimensions("strip-top", [6., 3., 6., 1.5])?;
    use mechacad_kernel::ops::blend::Blend;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::blended(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[0., 0.], [r, 0.], [q, h], [0., h]],
        &[
            (1, Blend::Round { radius: f }),
            (2, Blend::Round { radius: f }),
        ],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, b, line| !line && b[1] == h)
    })
}

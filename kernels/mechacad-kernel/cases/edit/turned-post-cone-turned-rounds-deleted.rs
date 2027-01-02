{
    let [r, q, h, z, f] = dimensions("restore-tapered-stem", [5., 2., 6., 4., 1.])?;
    use mechacad_kernel::ops::blend::Blend;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::blended(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[0., 0.], [r, 0.], [r, h], [q, h + z], [0., h + z]],
        &[(2, Blend::Round { radius: f })],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    let stock = stock.split_turn(1.)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, _, straight| !straight)
    })
}

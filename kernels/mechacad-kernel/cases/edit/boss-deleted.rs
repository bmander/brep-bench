{
    let [x, y, r, h] = dimensions("drop-stem", [8., 4., 3., 8.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::polygon(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[0., -y], [x, -y], [x, 0.], [r, 0.], [r, h], [0., h]],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |a, b, _| a[1] > 0. || b[1] > 0.)
    })
}

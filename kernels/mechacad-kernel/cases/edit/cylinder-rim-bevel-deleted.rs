{
    let [r, h, t] = dimensions("restore-drum", [6., 10., 2.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::polygon(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[[0., 0.], [r, 0.], [r, h - t], [r - t, h], [0., h]],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |a, b, _| a[0] != b[0] && a[1] != b[1])
    })
}

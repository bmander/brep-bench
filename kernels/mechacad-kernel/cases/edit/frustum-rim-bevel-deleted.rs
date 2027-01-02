{
    let [r, q, h, z, d] = dimensions("strip-rim", [6., 3., 6., 1., 1.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::polygon(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[
            [0., 0.],
            [r, 0.],
            [q + (r - q) * z / h, h - z],
            [q - d, h],
            [0., h],
        ],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |a, b, _| a[1] == h - z && b[1] == h)
    })
}

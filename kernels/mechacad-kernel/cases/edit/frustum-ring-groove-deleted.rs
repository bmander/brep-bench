{
    let [r, q, h, a, b, c] = dimensions("strip-taper-groove", [6., 3., 20., 8., 4., 4.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::polygon(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[
            [0., 0.],
            [r, 0.],
            [r - (r - q) * a / h, a],
            [c, a],
            [c, a + b],
            [r - (r - q) * (a + b) / h, a + b],
            [q, h],
            [0., h],
        ],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |u, v, _| {
            [u, v].iter().all(|p| p[1] >= a && p[1] <= a + b)
        })
    })
}

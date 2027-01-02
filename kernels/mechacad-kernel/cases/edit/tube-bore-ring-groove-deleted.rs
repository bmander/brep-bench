{
    let [r, q, h, a, b, c] = dimensions("strip-inner-groove", [10., 4., 20., 8., 4., 6.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::polygon(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[
            [q, 0.],
            [r, 0.],
            [r, h],
            [q, h],
            [q, a + b],
            [c, a + b],
            [c, a],
            [q, a],
        ],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |u, v, _| {
            [u, v].iter().all(|p| p[1] >= a && p[1] <= a + b)
        })
    })
}

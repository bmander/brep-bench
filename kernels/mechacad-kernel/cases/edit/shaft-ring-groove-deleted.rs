{
    let [r, h, t, z, w] = dimensions("restore-groove", [5., 20., 1., 10., 2.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let profile = Profile::polygon(
        _input.in_axes([1., 0., 0.], [0., 0., 1.])?,
        &[
            [0., 0.],
            [r, 0.],
            [r, z - w],
            [r - t, z - w],
            [r - t, z + w],
            [r, z + w],
            [r, h],
            [0., h],
        ],
    )?;
    let stock = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |a, b, _| {
            [a, b].iter().all(|p| p[1] >= z - w && p[1] <= z + w)
        })
    })
}

{
    let [x, y, h, a, b] = dimensions("restore-step", [20., 15., 8., 5., 5.])?;
    use mechacad_kernel::ops::{Profile, extrude};
    let profile = Profile::polygon(
        _input,
        &[[0., 0.], [x, 0.], [x, b], [a, b], [a, y], [0., y]],
    )?;
    let stock = extrude(&profile, [0., 0., h])?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |u, v, _| u == [a, b] || v == [a, b])
    })
}

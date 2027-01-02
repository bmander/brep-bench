{
    let [x, y, a, b, h, r] = dimensions("strip-inside", [20., 15., 5., 5., 8., 2.])?;
    use mechacad_kernel::ops::blend::Blend;
    use mechacad_kernel::ops::{Profile, extrude};
    let profile = Profile::blended(
        _input,
        &[[0., 0.], [x, 0.], [x, b], [a, b], [a, y], [0., y]],
        &[(3, Blend::Round { radius: r })],
    )?;
    let stock = extrude(&profile, [0., 0., h])?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, _, straight| !straight)
    })
}

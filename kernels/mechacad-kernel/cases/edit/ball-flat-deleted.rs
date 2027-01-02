{
    let [r, z] = dimensions("restore-ball", [5., 3.])?;
    use mechacad_kernel::ops::Opening;
    let stock = _input.spherical_slice(r, [-r, z])?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::end_plane(part, Opening::Top)
    })
}

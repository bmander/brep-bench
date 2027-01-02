{
    let [r, h, t] = dimensions("restore-drum", [5., 20., 4.])?;
    use mechacad_kernel::{Boolean, boolean_general};
    let shaft = _input.cylinder(r, h)?;
    let bounds = _input.block_between([-t, -r - 1., 0.], [t, r + 1., h])?;
    let stock = boolean_general(&shaft, &bounds, Boolean::Common)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::lateral_planes(part)
    })
}

{
    let [r, h, w, y, z, d] = dimensions("strip-channel", [5., 20., 1., 6., 8., 3.])?;
    use mechacad_kernel::{Boolean, boolean_general};
    let shaft = _input.cylinder(r, h)?;
    let bounds = _input.block_between([-w, -y, z], [w, -d, h])?;
    let stock = boolean_general(&shaft, &bounds, Boolean::Cut)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::lateral_planes(part)
    })
}

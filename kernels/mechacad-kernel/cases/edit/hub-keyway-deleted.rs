{
    let [r, q, h, w, d] = dimensions("strip-bore-channel", [10., 4., 20., 1., 5.])?;
    use mechacad_kernel::{Boolean, boolean_general};
    let body = _input.cylinder(r, h)?;
    let bore = _input.cylinder(q, h)?;
    let slot = _input.block_between([-w, -d, 0.], [w, 0., h])?;
    let tool = boolean_general(&bore, &slot, Boolean::Union)?;
    let stock = boolean_general(&body, &tool, Boolean::Cut)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::lateral_planes(part)
    })
}

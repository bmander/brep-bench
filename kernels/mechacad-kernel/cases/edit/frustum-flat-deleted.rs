{
    let [r, q, h, d] = dimensions("strip-flat", [6., 3., 20., 4.])?;
    use mechacad_kernel::{Boolean, boolean_general};
    let blank = _input.frustum(r, q, h)?;
    let keep = _input.half_space([0., -d, 0.], [0., -1., 0.])?;
    let stock = boolean_general(&blank, keep, Boolean::Common)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::lateral_planes(part)
    })
}

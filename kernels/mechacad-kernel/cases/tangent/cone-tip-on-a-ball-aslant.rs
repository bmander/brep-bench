{
    let [r, h, q] = dimensions("tip-contact", [5., 8., 2.])?;
    use mechacad_kernel::{Boolean, Placement};
    let tilt = Placement::from_plane([0.; 3], [1., -0.3, 6.], [1., 0., 0.])?;
    let tool = tilt.frustum(0., r, h)?;
    let stock = _input.sphere(q)?;
    crate::solid_in::combine(
        _input.locate([0., 0., -q], &stock)?,
        _input.member(&tool),
        Boolean::Union,
    )
}

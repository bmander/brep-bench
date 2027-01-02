{
    let [r, q, h, d] = dimensions("joined-crossing", [2., 5.5, 13., 0.000005])?;
    use mechacad_kernel::{Boolean, Placement};
    let p = Placement::IDENTITY;
    let x = p.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let y = p
        .at([0., 0., r + q - d])?
        .in_axes([1., 0., 0.], [0., 0., -1.])?;
    let a = x.cylinder_between(r, -h, h)?;
    let b = y.cylinder_between(q, -h, h)?;
    crate::solid_in::combine(
        _input.member(&a),
        _input.member(&b),
        Boolean::Union,
    )
}

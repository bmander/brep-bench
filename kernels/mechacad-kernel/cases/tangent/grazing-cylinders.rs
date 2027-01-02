{
    let [r, h, d] = dimensions("overlap-crossing", [5., 15., 0.01])?;
    use mechacad_kernel::{Boolean, Placement};
    let p = Placement::IDENTITY;
    let x = p.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let y = p
        .at([0., 0., 2. * r - d])?
        .in_axes([1., 0., 0.], [0., 0., -1.])?;
    let a = x.cylinder_between(r, -h, h)?;
    let b = y.cylinder_between(r, -h, h)?;
    crate::solid_in::combine(
        _input.member(&a),
        _input.member(&b),
        Boolean::Common,
    )
}

{
    let [r, h, d] = dimensions("equal-crossing", [3.5, 7., 0.0002])?;
    use mechacad_kernel::{Boolean, Placement};
    let p = Placement::IDENTITY;
    let x = p.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let y = p.at([0., 0., d])?.in_axes([1., 0., 0.], [0., 0., -1.])?;
    let a = x.cylinder_between(r, -h, h)?;
    let b = y.cylinder_between(r, -h, h)?;
    crate::solid_in::combine(
        _input.member(&a),
        _input.member(&b),
        Boolean::Common,
    )
}

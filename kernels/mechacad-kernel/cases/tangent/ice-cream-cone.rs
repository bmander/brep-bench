{
    let [r, h] = dimensions("tangent-cap", [12., 16.])?;
    let len = r.hypot(h);
    use mechacad_kernel::Boolean;
    let cone = _input.frustum(0., r, h)?;
    let ball = _input.sphere(r * len / h)?;
    crate::solid_in::combine(
        _input.locate([0., 0., -len * len / h], &cone)?,
        &ball,
        Boolean::Union,
    )
}

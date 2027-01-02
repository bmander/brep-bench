{
    let [r] = dimensions("rim-ball-bowl", [5.])?;
    use mechacad_kernel::Boolean;
    let cup = _input.paraboloid((2. * r * r).sqrt(), r)?;
    let ball = _input.sphere(r)?;
    crate::solid_in::combine(
        &cup,
        _input.locate([0., 0., r], &ball)?,
        Boolean::Union,
    )
}

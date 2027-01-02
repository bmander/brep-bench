{
    let [r, h] = dimensions("half-post", [5., 10.])?;
    use mechacad_kernel::Boolean;
    let block = _input.block(2. * r, 2. * r, h)?;
    let boss = _input.cylinder(r, h)?;
    crate::solid_in::combine(
        &block,
        _input.locate([2. * r, r, 0.], &boss)?,
        Boolean::Union,
    )
}

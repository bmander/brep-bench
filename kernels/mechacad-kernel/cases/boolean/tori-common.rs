{
    let [c, r, d] = dimensions("intersect-rings", [5., 2., 1.])?;
    use mechacad_kernel::Boolean;
    let a = _input.torus(c, r)?;
    let b = _input.torus(c, r)?;
    let low = _input.locate([0., 0., -d], &a)?;
    let high = _input.locate([0., 0., d], &b)?;
    crate::solid_in::combine(low, high, Boolean::Common)
}

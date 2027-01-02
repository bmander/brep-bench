{
    let [a, b, h] = dimensions("annulus", [3., 5., 10.])?;
    use mechacad_kernel::Boolean;
    let first = _input.cylinder_between(b, 0., h)?;
    let b = _input.cylinder_between(a, -1., h + 1.)?;
    crate::solid_in::combine(&first, &b, Boolean::Cut)
}

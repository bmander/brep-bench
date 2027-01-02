{
    let [a, b, h] = dimensions("annulus", [4.99997, 5., 10.])?;
    use mechacad_kernel::Boolean;
    let first = _input.cylinder_between(b, 0., h)?;
    let b = _input.cylinder_between(a, 0., h)?;
    crate::solid_in::combine(&first, &b, Boolean::Cut)
}

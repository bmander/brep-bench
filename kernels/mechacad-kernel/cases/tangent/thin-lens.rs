{
    let [r, q, d] = dimensions("balls-common", [5., 5., 9.999999])?;
    use mechacad_kernel::Boolean;
    let first = _input.sphere(r)?;
    let local = mechacad_kernel::ops::sphere(q)?;
    let b = _input.at([d, 0., 0.])?.instance(&local);
    crate::solid_in::combine(&first, b, Boolean::Common)
}

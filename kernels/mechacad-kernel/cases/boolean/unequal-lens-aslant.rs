{
    let [a, b, x, y, z] = dimensions("oblique-lens", [5.511, 3.317, 4.231, 3.467, 2.653])?;
    use mechacad_kernel::Boolean;
    let a = _input.sphere(a)?;
    let local = mechacad_kernel::ops::sphere(b)?;
    let b = _input.at([x, y, z])?.instance(&local);
    crate::solid_in::combine(&a, b, Boolean::Common)
}

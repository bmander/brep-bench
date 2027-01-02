{
    let [r, h, q, z] = dimensions("shaft-steps", [5., 10., 3., 10.])?;
    use mechacad_kernel::Boolean;
    let a = _input.cylinder_between(r, 0., h)?;
    let b = _input.cylinder_between(q, h, h + z)?;
    crate::solid_in::combine(&a, &b, Boolean::Union)
}

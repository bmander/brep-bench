{
    let [q, h, d] = dimensions("widen-cylinder", [0.00075, 0.0015, 0.01])?;
    let r = q * (1. + d);
    use mechacad_kernel::Boolean;
    let a = _input.cylinder_between(r, 0., h)?;
    let b = _input.cylinder_between(q, 0., h)?;
    crate::solid_in::combine(&a, &b, Boolean::Cut)
}

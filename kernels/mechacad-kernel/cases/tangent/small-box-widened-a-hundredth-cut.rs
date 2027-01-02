{
    let [q, h, d] = dimensions("widen-box", [0.00075, 0.0015, 0.01])?;
    let r = q * (1. + d);
    use mechacad_kernel::Boolean;
    let a = _input.block_between([-r, -r, 0.], [r, r, h])?;
    let b = _input.block_between([-q, -q, 0.], [q, q, h])?;
    crate::solid_in::combine(&a, &b, Boolean::Cut)
}

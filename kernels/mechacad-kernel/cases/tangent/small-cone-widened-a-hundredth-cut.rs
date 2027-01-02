{
    let [q, h, d] = dimensions("widen-cone", [0.00075, 0.0015, 0.01])?;
    let r = q * (1. + d);
    use mechacad_kernel::Boolean;
    let outer = _input.frustum(r, 0., h)?;
    let inner = _input.frustum(q, 0., h)?;
    crate::solid_in::combine(&outer, &inner, Boolean::Cut)
}

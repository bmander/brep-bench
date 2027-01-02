{
    let [r, h, d] = dimensions("thin-taper", [5., 10., 0.001])?;
    use mechacad_kernel::Boolean;
    let outer = _input.frustum(r, 0., h)?;
    let inner = _input.frustum(r - d, 0., h)?;
    crate::solid_in::combine(&outer, &inner, Boolean::Cut)
}

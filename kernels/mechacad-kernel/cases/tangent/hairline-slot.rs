{
    let [x, d] = dimensions("narrow-slot", [10., 1e-6])?;
    use mechacad_kernel::Boolean;
    let a = _input.block_between([0.; 3], [x; 3])?;
    let b = _input.block_between([x / 2., -1., x / 2.], [x / 2. + d, x + 1., x + 1.])?;
    crate::solid_in::combine(&a, &b, Boolean::Cut)
}

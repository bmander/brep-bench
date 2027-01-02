{
    let [x, y, h, a, b] = dimensions("blocks-common", [10., 10., 10., 5., 5.])?;
    use mechacad_kernel::Boolean;
    let first = _input.block_between([0.; 3], [x, y, h])?;
    let b = _input.block_between([a, b, 0.], [a + x, b + y, h])?;
    crate::solid_in::combine(&first, &b, Boolean::Common)
}

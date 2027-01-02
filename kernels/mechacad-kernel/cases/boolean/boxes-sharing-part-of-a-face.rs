{
    let [x, y, h, d] = dimensions("joined-step", [10., 10., 10., 5.])?;
    use mechacad_kernel::Boolean;
    let first = _input.block_between([0.; 3], [x, y, h])?;
    let b = _input.block_between([d, 0., h], [d + x, y, 2. * h])?;
    crate::solid_in::combine(&first, &b, Boolean::Union)
}

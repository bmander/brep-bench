{
    let [x, y, z, w] = dimensions("joined-block", [10., 10., 10., 10.])?;
    use mechacad_kernel::Boolean;
    let first = _input.block_between([0.; 3], [x, y, z])?;
    let b = _input.block_between([x, 0., 0.], [x + w, y, z])?;
    crate::solid_in::combine(&first, &b, Boolean::Union)
}

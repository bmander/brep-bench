{
    let [x, y, h, m] = dimensions("thin-wedge", [5., 5., 10., 1e-6])?;
    use mechacad_kernel::Boolean;
    let block = _input.block_between([-x, -y, -h], [x, y, 0.])?;
    let above = _input.half_space([0.; 3], [0., m, -1.])?;
    crate::solid_in::combine(&block, above, Boolean::Common)
}

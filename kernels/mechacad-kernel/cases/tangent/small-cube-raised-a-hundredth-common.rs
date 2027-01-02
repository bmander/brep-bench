{
    let [a, d] = dimensions("shift-box-common", [0.0015, 0.000015])?;
    use mechacad_kernel::Boolean;
    let first = _input.block_between([0.; 3], [a; 3])?;
    let b = _input.block_between([0., 0., d], [a, a, a + d])?;
    crate::solid_in::combine(&first, &b, Boolean::Common)
}

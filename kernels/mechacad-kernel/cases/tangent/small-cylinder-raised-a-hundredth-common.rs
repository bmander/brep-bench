{
    let [r, h, d] = dimensions("shift-drum-common", [0.00075, 0.0015, 0.000015])?;
    use mechacad_kernel::Boolean;
    let first = _input.cylinder_between(r, 0., h)?;
    let b = _input.cylinder_between(r, d, h + d)?;
    crate::solid_in::combine(&first, &b, Boolean::Common)
}

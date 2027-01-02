{
    let [r, h, slope] = dimensions("taper-sector", [5., 10., 4.])?;
    use mechacad_kernel::Boolean;
    let cone = _input.frustum(r, 0., h)?;
    let plane = _input.half_space([0., 0., h], [slope, 0., 1.])?;
    crate::solid_in::combine(&cone, plane, Boolean::Common)
}

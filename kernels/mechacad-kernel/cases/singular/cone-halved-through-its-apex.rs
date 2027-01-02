{
    let [r, h] = dimensions("half-cone", [5., 10.])?;
    use mechacad_kernel::Boolean;
    let cone = _input.frustum(r, 0., h)?;
    let plane = _input.half_space([0., 0., h], [-1., 0., 0.])?;
    crate::solid_in::combine(&cone, plane, Boolean::Common)
}

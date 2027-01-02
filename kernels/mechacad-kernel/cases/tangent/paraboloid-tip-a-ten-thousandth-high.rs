{
    let [r, h, z] = dimensions("parabolic-tip", [8., 8., 1e-4])?;
    use mechacad_kernel::Boolean;
    let bowl = _input.paraboloid(r, h)?;
    let below = _input.half_space([0., 0., z], [0., 0., 1.])?;
    crate::solid_in::combine(&bowl, below, Boolean::Common)
}

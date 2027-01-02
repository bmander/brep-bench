{
    let [r, z] = dimensions("thin-cap", [5., 1e-4])?;
    use mechacad_kernel::Boolean;
    let a = _input.sphere(r)?;
    let b = _input.half_space([0., 0., r - z], [0., 0., -1.])?;
    crate::solid_in::combine(&a, b, Boolean::Common)
}

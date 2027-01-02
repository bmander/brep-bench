{
    let [r] = dimensions("through-pole", [5.])?;
    use mechacad_kernel::Boolean;
    let a = _input.sphere(r)?;
    let b = _input.half_space([0., 0., r], [1., 0., 1.])?;
    crate::solid_in::combine(&a, b, Boolean::Common)
}

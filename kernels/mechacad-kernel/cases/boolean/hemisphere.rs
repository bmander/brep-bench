{
    let [r] = dimensions("half-ball", [5.])?;
    use mechacad_kernel::Boolean;
    let first = _input.sphere(r)?;
    let b = _input.half_space([0.; 3], [0., 0., -1.])?;
    crate::solid_in::combine(&first, b, Boolean::Common)
}

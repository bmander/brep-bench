{
    let [a] = dimensions("edge-sphere", [5.])?;
    use mechacad_kernel::Boolean;
    let cube = _input.block_between([-a; 3], [a; 3])?;
    let ball = _input.sphere_squared(2. * a * a)?;
    crate::solid_in::combine(&cube, &ball, Boolean::Common)
}

{
    let [r, h] = dimensions("viviani-common", [10., 12.])?;
    use mechacad_kernel::Boolean;
    let ball = _input.sphere(r)?;
    let cylinder = _input.cylinder_between(r / 2., -h, h)?;
    let tool = _input.locate([r / 2., 0., 0.], &cylinder)?;
    crate::solid_in::combine(&ball, tool, Boolean::Common)
}

{
    let [r, h] = dimensions("viviani-common", [10000., 12000.])?;
    use mechacad_kernel::{Boolean, boolean};
    let ball = _input.sphere(r)?;
    let cylinder = _input.cylinder_between(r / 2., -h, h)?;
    let tool = _input.locate([r / 2., 0., 0.], &cylinder)?;
    boolean(&ball, tool, Boolean::Common)
}

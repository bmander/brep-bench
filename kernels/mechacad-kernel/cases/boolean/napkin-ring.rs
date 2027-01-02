{
    let [r, a] = dimensions("bored-ball", [5., 3.])?;
    use mechacad_kernel::Boolean;
    let ball = _input.sphere(r)?;
    let tool = _input.cylinder_between(a, -r - 1., r + 1.)?;
    crate::solid_in::combine(&ball, &tool, Boolean::Cut)
}

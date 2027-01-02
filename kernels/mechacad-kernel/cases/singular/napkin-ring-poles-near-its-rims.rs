{
    let [r, q] = dimensions("bored-ball", [5., 3.])?;
    use mechacad_kernel::Boolean;
    let ball = _input
        .oriented([q + 0.1, 0., ((r - q) * (r + q)).sqrt()], [0., 1., 0.])?
        .sphere(r)?;
    let tool = _input.cylinder_between(q, -r - 1., r + 1.)?;
    crate::solid_in::combine(&ball, &tool, Boolean::Cut)
}

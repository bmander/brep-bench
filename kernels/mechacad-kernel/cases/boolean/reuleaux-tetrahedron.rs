{
    let [r] = dimensions("tetra-spheres", [10.])?;
    use mechacad_kernel::Boolean;

    let ball = _input.sphere(r)?;
    let mut result = ball.clone();
    for c in [
        [r, 0., 0.],
        [r / 2., r * 3f64.sqrt() / 2., 0.],
        [r / 2., r * 3f64.sqrt() / 6., r * (2f64 / 3.).sqrt()],
    ] {
        result = crate::solid_in::combine(
            &result,
            _input.locate(c, &ball)?,
            Boolean::Common,
        )?;
    }
    Ok(result)
}

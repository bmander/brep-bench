{
    let [w, d, t, a, b, e] = dimensions("cross-bore", [14., 8., 4., 1.25, 1.4, 0.5])?;
    use mechacad_kernel::Boolean;
    let mut plate = _input.block_between([0.; 3], [w, d, t])?;
    let tool = _input.cylinder_between(a, -1., t + 1.)?;
    for x in [w / 4., 3. * w / 4.] {
        plate = crate::solid_in::combine(
            &plate,
            _input.locate([x, d / 2., 0.], &tool)?,
            Boolean::Cut,
        )?;
    }
    let axis = _input.in_axes([0., 0., 1.], [0., -1., 0.])?;
    let cross = axis.cylinder_between(b, -1., w + 1.)?;
    crate::solid_in::combine(
        &plate,
        axis.locate([t / 2., -d / 2. - e, 0.], &cross)?,
        Boolean::Cut,
    )
}

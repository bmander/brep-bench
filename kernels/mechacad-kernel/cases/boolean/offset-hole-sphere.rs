{
    let [r, q, d, h] = dimensions("eccentric-hole", [20., 6., 5., 25.])?;
    use mechacad_kernel::Boolean;
    let local = _input.in_axes([1., 0., 0.], [0., 0., -1.])?;
    let sphere = local.sphere(r)?;
    let drill = local.cylinder_between(q, -h, h)?;
    crate::solid_in::combine(
        &sphere,
        local.locate([d, 0., 0.], &drill)?,
        Boolean::Cut,
    )
}

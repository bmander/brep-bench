{
    let [a0, b0, c0, d0, e0, x, y, z, u, v] = dimensions(
        "nested-spheres",
        [10., 8., 6., 4., 2., 1., 1., 1., 0.5, 0.5],
    )?;
    use mechacad_kernel::Boolean;
    let a = _input.sphere(a0)?;
    let b = _input.sphere(b0)?;
    let c = _input.sphere(c0)?;
    let d = _input.sphere(d0)?;
    let e = _input.sphere(e0)?;
    let outer =
        crate::solid_in::combine(&a, _input.locate([x, 0., 0.], &b)?, Boolean::Cut)?;
    let inner = crate::solid_in::combine(
        _input.locate([x, y, 0.], &c)?,
        _input.locate([x, y, z], &d)?,
        Boolean::Cut,
    )?;
    let shells = crate::solid_in::combine(&outer, &inner, Boolean::Union)?;
    crate::solid_in::combine(
        &shells,
        _input.locate([x, y + u, z + v], &e)?,
        Boolean::Union,
    )
}

{
    let [r, d] = dimensions("pole-union", [5., 6.])?;
    let t = d * d / (2. * r);
    use mechacad_kernel::Boolean;
    let a = _input.sphere(r)?;
    let local = mechacad_kernel::ops::sphere(r)?;
    let b = _input
        .at([((d - t) * (d + t)).sqrt(), 0., t])?
        .instance(&local);
    crate::solid_in::combine(&a, b, Boolean::Union)
}

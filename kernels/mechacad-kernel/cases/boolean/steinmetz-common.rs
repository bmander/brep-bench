{
    let [r, u, v] = dimensions("steinmetz-common", [5., 15., 15.])?;
    use mechacad_kernel::Boolean;
    let x = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let y = _input.in_axes([0., 0., 1.], [1., 0., 0.])?;
    let first = x.cylinder_between(r, -u, u)?;
    let b = y.cylinder_between(r, -v, v)?;
    crate::solid_in::combine(&first, &b, Boolean::Common)
}

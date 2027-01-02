{
    let [r, h, z, t] = dimensions("stacked-equal", [5., 10., 6., 10.])?;
    use mechacad_kernel::Boolean;
    let a = _input.cylinder_between(r, 0., h)?;
    let turn = _input.in_axes([0., 1., 0.], [-1., 0., 0.])?;
    let b = turn.cylinder_between(r, z, z + t)?;
    crate::solid_in::combine(&a, &b, Boolean::Union)
}

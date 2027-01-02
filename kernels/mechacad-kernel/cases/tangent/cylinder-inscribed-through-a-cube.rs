{
    let [a, h] = dimensions("inscribed-rod", [5., 10.])?;
    use mechacad_kernel::Boolean;
    let x = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let cube = x.block_between([-a; 3], [a; 3])?;
    let pin = x.cylinder_between(a, -h, h)?;
    crate::solid_in::combine(&cube, &pin, Boolean::Union)
}

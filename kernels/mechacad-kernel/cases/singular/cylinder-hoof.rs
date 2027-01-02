{
    let [r, h, angle] = dimensions("cylindrical-hoof", [5., 10., 30.])?;
    use mechacad_kernel::Boolean;
    let drum = _input.cylinder_between(r, -1., h)?;
    let above = _input.half_space([0.; 3], [0., 0., -1.])?;
    let below = _input.half_space([0.; 3], [-angle.to_radians().tan(), 0., 1.])?;
    let stock = crate::solid_in::combine(&drum, above, Boolean::Common)?;
    crate::solid_in::combine(&stock, below, Boolean::Common)
}

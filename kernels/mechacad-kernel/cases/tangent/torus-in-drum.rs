{
    let [c, r, h] = dimensions("banded-torus", [10., 3., 1.])?;
    use mechacad_kernel::Boolean;
    let ring = _input.torus(c, r)?;
    let stock = _input.cylinder_between(c + r, -h, h)?;
    crate::solid_in::combine(&stock, &ring, Boolean::Union)
}

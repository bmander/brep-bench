{
    let [r, h] = dimensions("banded-sphere", [5., 3.])?;
    use mechacad_kernel::Boolean;
    let ball = _input.sphere(r)?;
    let band = _input.cylinder_between(r, -h, h)?;
    crate::solid_in::combine(&ball, &band, Boolean::Union)
}

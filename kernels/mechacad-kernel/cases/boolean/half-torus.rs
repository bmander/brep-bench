{
    let [c, r] = dimensions("half-ring", [10., 2.])?;
    use mechacad_kernel::Boolean;
    let ring = _input.torus(c, r)?;
    let keep = _input.half_space([0.; 3], [-1., 0., 0.])?;
    crate::solid_in::combine(&ring, keep, Boolean::Common)
}

{
    let [c, r] = dimensions("villarceau", [5., 3.])?;
    use mechacad_kernel::Boolean;

    let ring = _input.torus(c, r)?;
    let below = _input.half_space([0.; 3], [-r / 1., 0., ((c - r) * (c + r)).sqrt() / 1.])?;
    crate::solid_in::combine(&ring, below, Boolean::Common)
}

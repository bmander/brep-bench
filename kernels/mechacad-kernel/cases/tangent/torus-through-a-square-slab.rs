{
    let [c, r, h] = [10., 3., 1.];
    use mechacad_kernel::Boolean;
    let ring = _input.torus(c, r)?;
    let stock = _input.block_between([-(c + r), -(c + r), -h], [c + r, c + r, h])?;
    crate::solid_in::combine(&stock, &ring, Boolean::Union)
}

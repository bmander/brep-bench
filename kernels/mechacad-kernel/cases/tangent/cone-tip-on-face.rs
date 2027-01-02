{
    let [x, y, z, r, h] = dimensions("taper-in-box", [10., 10., 10., 5., 15.])?;
    use mechacad_kernel::Boolean;
    let stock = _input.block_between([-x, -y, 0.], [x, y, z])?;
    let tool = _input.frustum(0., r, h)?;
    crate::solid_in::combine(&stock, &tool, Boolean::Union)
}

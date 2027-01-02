{
    let [x, y, z, r, h] = dimensions("bowl-in-box", [10., 10., 10., 10., 12.5])?;
    use mechacad_kernel::Boolean;
    let stock = _input.block_between([-x, -y, 0.], [x, y, z])?;
    let bowl = _input.paraboloid(r, h)?;
    crate::solid_in::combine(&stock, &bowl, Boolean::Union)
}

{
    let [x, y, h, r] = dimensions("box-drilled", [10., 10., 10., 3.])?;
    use mechacad_kernel::{Boolean, ops};
    let stock = _input.block(x, y, h)?;
    let cutter = ops::cylinder_between(r, -1., h + 1.)?;
    crate::solid_in::combine(
        &stock,
        _input.locate([x / 2., y / 2., 0.], &cutter)?,
        Boolean::Cut,
    )
}

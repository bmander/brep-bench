{
    let [r, q, h, gap] = dimensions("near-bore", [5., 4., 10., 1e-6])?;
    use mechacad_kernel::{Boolean, ops};
    let stock = _input.cylinder(r, h)?;
    let tool = ops::cylinder_between(q, -1., h + 1.)?;
    crate::solid_in::combine(
        &stock,
        _input.locate([r - q - gap, 0., 0.], &tool)?,
        Boolean::Cut,
    )
}

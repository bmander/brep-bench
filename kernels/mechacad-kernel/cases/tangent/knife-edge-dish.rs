{
    let [r, h] = dimensions("scooped-drum", [5., 10.])?;
    use mechacad_kernel::{Boolean, ops};
    let stock = _input.cylinder(r, h)?;
    let tool = ops::sphere(r)?;
    crate::solid_in::combine(
        &stock,
        _input.locate([0., 0., h], &tool)?,
        Boolean::Cut,
    )
}

{
    let [r] = dimensions("circumscribed-block", [5.])?;
    use mechacad_kernel::{Boolean, ops};
    let stock = _input.block(2. * r, 2. * r, 2. * r)?;
    let ball = ops::sphere(r)?;
    crate::solid_in::combine(
        &stock,
        _input.locate([r; 3], &ball)?,
        Boolean::Union,
    )
}

{
    let [x, y, h, r] = dimensions("ball-pocket", [10., 10., 10., 5.])?;
    use mechacad_kernel::{Boolean, ops};
    let block = _input.block_between([-x, -y, -h], [x, y, 0.])?;
    let tool = ops::sphere(r)?;
    crate::solid_in::combine(
        &block,
        _input.locate([0.; 3], &tool)?,
        Boolean::Cut,
    )
}

{
    use crate::solid_in::Parallel as _;
    // Both places are zero, so no factor moves them.
    let [u, v] = drawn([("x", 0.), ("y", 0.)])?;
    let [x, y, h, r, d] = parameters("bored-through", [
        ("length", 20.), ("width", 20.), ("thickness", 4.), ("radius", 3.), ("growth", 1.),
    ])?;
    let plate = _input.block_between([-x / 2., -y / 2., 0.], [x / 2., y / 2., h])?;
    let hole = _input.at([u, v, 0.])?.cylinder_between(r, -1., h + 1.)?;
    crate::solid_in::combine(&plate, &hole, mechacad_kernel::Boolean::Cut)?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

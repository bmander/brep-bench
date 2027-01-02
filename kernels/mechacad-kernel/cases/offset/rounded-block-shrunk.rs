{
    use crate::solid_in::Parallel as _;
    use mechacad_kernel::ops::blend::{Blend, EdgeSet};
    let [x, y, h, radius, d] = parameters("rounded-shrunk", [
        ("length", 10.), ("width", 8.), ("height", 6.), ("round", 1.), ("shrink", 2.),
    ])?;
    let block = _input.block(x, y, h)?;
    if radius == 0. {
        return block.parallel(-d, mechacad_kernel::ops::Join::Round);
    }
    let part = crate::solid_in::model(block)?;
    part.fillet_edges(EdgeSet::new(part.edges()), Blend::Round { radius })?
        .parallel(-d, mechacad_kernel::ops::Join::Round)
}

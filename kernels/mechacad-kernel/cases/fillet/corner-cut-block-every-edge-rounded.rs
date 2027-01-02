{
    let [x, y, z, radius] = [20., 14., 10., 1.5];
    use mechacad_kernel::ops::blend::{Blend, Corner, EdgeSet};
    let block = crate::stock::cut_corner(_input, [x, y, z], [6., 4., 2.])?;
    let part = crate::solid_in::model(block)?;
    let all = EdgeSet::new(part.edges()).corner(Corner::Rolling);
    part.fillet_edges(all, Blend::Round { radius })
}

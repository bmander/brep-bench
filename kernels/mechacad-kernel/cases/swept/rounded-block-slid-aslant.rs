{
    let [x, y, z, u, v, w, r] = dimensions("slid-rounded", [10., 6., 4., 8., 5., 3., 1.])?;
    use mechacad_kernel::ops::Motion;
    let tool = _input.block(x, y, z)?;
    use mechacad_kernel::ops::blend::{Blend, Corner, EdgeSet};
    let tool = {let part=crate::solid_in::model(tool)?; part.fillet_edges(EdgeSet::new(part.edges()).corner(Corner::Rolling),Blend::Round { radius: r })}?;
    tool.swept(Motion::Translate([u, v, w]))
}

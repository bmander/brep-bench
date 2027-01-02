{
    use mechacad_kernel::ops::blend::{Blend, EdgeSet};
    let [r, h, radius] = parameters("rim-rounded", [("radius", 5.), ("height", 10.), ("round", 1.)])?;
    let part = crate::solid_in::model(_input.cylinder(r, h)?)?;
    part.fillet_edges(EdgeSet::on_circle(&part, [r, h]), Blend::Round { radius })
}

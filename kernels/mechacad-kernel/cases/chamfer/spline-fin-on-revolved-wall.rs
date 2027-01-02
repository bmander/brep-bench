{
    use mechacad_kernel::ops::blend::{Blend, EdgeSet};
    let part = crate::solid_in::model(crate::wall::finned(_input)?)?;
    let roots = EdgeSet::new(crate::wall::roots(&part)?);
    part.chamfer_edges(roots, Blend::Distances { before: 0.05, after: 0.05 })
}

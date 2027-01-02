{
    use mechacad_kernel::ops::blend::{Blend, EdgeSet};
    let part = crate::solid_in::model(crate::wall::finned(_input)?)?;
    let roots = EdgeSet::new(crate::wall::roots(&part)?);
    part.fillet_edges(roots, Blend::Round { radius: 0.05 })
}

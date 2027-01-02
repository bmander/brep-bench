{
    let [a, b, r, h, lean, c] = dimensions("boss-root-round", [10., 5., 5., 12., 5., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, EdgeSet};
    let part = crate::solid_in::model(crate::stock::drafted_boss(_input, [a, b, r, h, lean])?)?;
    let root = part.edges().filter(|e| {
        e.ends().iter().all(|p| (p[2] - 5.).abs() < 1e-9 && p[0].abs() < a + r + 1. && p[1].abs() < b + r + 1.)
    });
    part.fillet_edges(EdgeSet::new(root), Blend::Round { radius: c })
}

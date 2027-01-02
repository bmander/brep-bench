{
    use crate::solid_in::Wall;
    use mechacad_kernel::ops::{Join, Opening, blend::{Blend, EdgeSet}};
    let [x, y, h, radius, t] = parameters("round-tray", [
        ("length", 20.), ("width", 14.), ("height", 10.), ("round", 2.), ("thickness", 1.),
    ])?;
    let part = crate::solid_in::model(_input.block(x, y, h)?)?;
    let edges = EdgeSet::new(part.edges().filter(|e| e.ends().iter().any(|p| p[2] == 0.)));
    part.fillet_edges(edges, Blend::Round { radius })?.wall(-t, &[Opening::Top], Join::Round)
}

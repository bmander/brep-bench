{
    let [x, y, h, radius, c] = dimensions("bevel-over-round", [30., 20., 12., 4., 1.5])?;
    use mechacad_kernel::ops::blend::Blend;
    let part = crate::solid_in::model(_input.block(x, y, h)?)?;
    let edge = crate::pick::corner(&part, ([0., 1., 0.], 0.), ([0., 0., 1.], h));
    let round = part.fillet_edges(edge, Blend::Round { radius })?;
    let part = crate::solid_in::model(round)?;
    let n = [1., 0., 0.];
    let rim = part.edges().filter(|&e| {
        // All of the end's rim but its back and its bottom edge.
        let [a, b] = e.ends();
        crate::pick::within(e, n, x) && !(a[1] == y && b[1] == y) && !(a[2] == 0. && b[2] == 0.)
    });
    let chain = mechacad_kernel::ops::blend::EdgeSet::new(rim);
    part.chamfer_edges(chain, Blend::Distances { before: c, after: c })
}

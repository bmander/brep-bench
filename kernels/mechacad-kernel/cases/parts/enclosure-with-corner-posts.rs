{
    let [h, r, t, top, q] = dimensions("posted-tray", [25., 6., 2., 20., 1.5])?;
    use mechacad_kernel::{Boolean::{Cut, Union}, ops::{Join, Opening, blend::Blend}};
    let (x, y) = (40., 25.);
    let block = _input.block_between([-x, -y, 0.], [x, y, h])?;
    let part = crate::solid_in::model(block)?;
    let uprights = part.edges().filter(|e| {
        let [a, b] = e.ends();
        a[2] != b[2]
    });
    let edges = mechacad_kernel::ops::blend::EdgeSet::new(uprights);
    let block = part.fillet_edges(edges, Blend::Round { radius: r })?;
    let mut shell = crate::solid_in::Wall::wall(block, -t, &[Opening::Top], Join::Round)?;
    for (u, v) in [(x - r, y - r), (r - x, y - r), (r - x, r - y), (x - r, r - y)] {
        let axis = _input.at([u, v, 0.])?;
        shell = crate::solid_in::combine(&shell, &axis.cylinder_between(r - t, t, top)?, Union)?;
        shell = crate::solid_in::combine(&shell, &axis.cylinder_between(q, 10., top + 1.)?, Cut)?;
    }
    Ok(shell)
}

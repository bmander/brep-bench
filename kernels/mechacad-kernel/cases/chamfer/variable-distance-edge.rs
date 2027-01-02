{
    let [x, y, h, a, b, t] = dimensions("linear-bevel", [10., 10., 10., 1., 3., 2.])?;
    let path = mechacad_kernel::ops::Profile::polygon(_input, &[[0., 0.], [x, 0.], [x, y], [0., y]])?;
    let part = crate::solid_in::model(mechacad_kernel::ops::extrude(&path, [0., 0., h])?)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::through(&part, &[[x, y]])?,
        mechacad_kernel::ops::blend::EdgeLaw::BevelEnds([[a, t], [b, t]]),
    )
}

{
    let [r, y, h] = dimensions("ridge", [2., 6., 10.])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let path = mechacad_kernel::ops::Profile::polygon(p, &[[0., 0.], [2. * r, 0.], [2. * r, y], [0., y]])?;
    let part = crate::solid_in::model(mechacad_kernel::ops::extrude(&path, [0., 0., h])?)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::through(&part, &[[2. * r, y], [0., y]])?,
        Blend::Distances {
            before: r,
            after: r,
        },
    )
}

{
    let [x, a, h] = dimensions("inner-bevel", [10., 3., 10.])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input
        .at([0., h, 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;
    let path =
        mechacad_kernel::ops::Profile::polygon(p, &[[0., 0.], [x, 0.], [x, a], [a, a], [a, x], [0., x]])?;
    let part = crate::solid_in::model(mechacad_kernel::ops::extrude(&path, [0., 0., h])?)?;
    part.chamfer_edges(
        mechacad_kernel::ops::blend::EdgeSet::through(&part, &[[a, a]])?,
        Blend::Distances {
            before: x - a,
            after: x - a,
        },
    )
}

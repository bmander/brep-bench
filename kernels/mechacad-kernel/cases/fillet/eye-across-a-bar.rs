{
    let [l, h, w, a, r] = dimensions("round-eye", [40., 5., 8., 14., 3.])?;
    let p = mechacad_kernel::Placement::IDENTITY;
    let stock = mechacad_kernel::boolean(
        &p.block_between([-l, -h, -w], [l, h, w])?,
        &p.cylinder_between(a, -w, w)?,
        mechacad_kernel::Boolean::Union,
    )?
    .placed(_input.in_axes([1., 0., 0.], [0., 0., 1.])?)?;
    let part = crate::solid_in::model(stock)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::wall_crossings(&part),
        mechacad_kernel::ops::blend::Blend::Round { radius: r },
    )
}

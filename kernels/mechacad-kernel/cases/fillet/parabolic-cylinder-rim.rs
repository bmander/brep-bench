{
    let [r, h, t] = dimensions("parabolic-end", [5., 10., 2.])?;
    use mechacad_kernel::ops::blend::Blend;
    let part = crate::solid_in::model(_input.cylinder(r, h)?)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_circle(&part, [r, h]),
        Blend::Conic {
            before: t,
            after: t,
            weight: 1.,
        },
    )
}

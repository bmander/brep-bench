{
    let [r, h, t] = dimensions("round-rim", [5., 10., 1.])?;
    use mechacad_kernel::ops::blend::Blend;
    let stock = _input.elliptic_cylinder([r, r], [0., h])?;
    let part = crate::solid_in::model(stock)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_circle(&part, [r, h]),
        Blend::Round { radius: t },
    )
}

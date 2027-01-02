{
    let [r, h, t] = dimensions("round-semicircle", [5., 10., 1.])?;
    crate::solid_in::half_round_bar(
        _input,
        r,
        h,
        |part| Ok(mechacad_kernel::ops::blend::EdgeSet::new(part.edges())),
        mechacad_kernel::ops::blend::Blend::Round { radius: t }.into(),
    )
}

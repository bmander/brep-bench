{
    let [r, h, a, b] = dimensions("elliptic-end", [5., 10., 1., 3.])?;
    use mechacad_kernel::ops::blend::Blend;
    let stock = _input.cylinder(r, h)?;
    let part = crate::solid_in::model(stock)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::on_circle(&part, [r, h]),
        Blend::Conic {
            before: b,
            after: a,
            weight: std::f64::consts::FRAC_1_SQRT_2,
        },
    )
}

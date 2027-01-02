{
    let [r, h, a, b] = dimensions("elliptic-end", [0.05, 0.1, 0.01, 0.03])?;
    use mechacad_kernel::ops::blend::Blend;
    let stock = _input.cylinder(r, h)?;
    crate::solid_in::blend_ends(stock,&[mechacad_kernel::ops::Opening::Top],
        Blend::Conic {
            before: b,
            after: a,
            weight: std::f64::consts::FRAC_1_SQRT_2,
        },
    )
}

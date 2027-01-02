{
    let [x, y, h, alpha, r] = dimensions("roof-round", [4., 5., 6., 0.5, 180.])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input;
    crate::solid_in::rails(
        p,
        &[
            [0., 0.],
            [2. * x, 0.],
            [2. * x, y],
            [x, y + x * alpha.to_radians().tan()],
            [0., y],
        ],
        h,
        &[[x, y + x * alpha.to_radians().tan()]],
        Blend::Round { radius: r },
    )
}

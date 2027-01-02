{
    let [x, a, h, r] = dimensions("round-apex", [10., 5., 6., 0.1])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input;
    crate::solid_in::rails(
        p,
        &[[0., 0.], [x, 0.], [x, x * a.to_radians().tan()]],
        h,
        &[[0., 0.]],
        Blend::Round { radius: r },
    )
}

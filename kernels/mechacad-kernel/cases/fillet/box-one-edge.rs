{
    let [x, y, h, t] = dimensions("edge-round", [10., 10., 10., 2.])?;
    use mechacad_kernel::ops::blend::Blend;

    let p = _input;
    crate::solid_in::rails(
        p,
        &[[0., 0.], [x, 0.], [x, y], [0., y]],
        h,
        &[[x, y]],
        Blend::Round { radius: t },
    )
}

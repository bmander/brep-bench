{
    let [r, h, a, b] = dimensions("vary-rim", [5., 6., 1., 2.])?;
    crate::solid_in::half_round_bar(
        _input.in_axes([0., -1., 0.], [1., 0., 0.])?,
        r,
        h,
        |part| Ok(crate::solid_in::upper_arc(part, h)),
        // The end with the lower coordinate comes first.
        mechacad_kernel::ops::blend::EdgeLaw::Linear([b, a]),
    )
}

{
    let [x, y, t, r, h] = dimensions("inside-arc", [100., 120., 20., 8., 10.])?;
    let f = _input
        .at([0., h / 2., 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;

    crate::solid_in::rails(
            f,
            &[[0., 0.], [t, 0.], [t, y - t], [x, y - t], [x, y], [0., y]],
            h,
            &[[t, y - t]],
            mechacad_kernel::ops::blend::Blend::Round { radius: r },
        )
}

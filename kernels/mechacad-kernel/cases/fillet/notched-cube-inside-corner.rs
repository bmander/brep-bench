{
    let [d, r] = dimensions("corner-cut", [10., 3.])?;
    let p = _input;

    crate::solid_in::corner(
        p,
        [[0., 0.], [2. * d, 2. * d]],
        [d, d, d],
        2. * d,
        r,
    )
}

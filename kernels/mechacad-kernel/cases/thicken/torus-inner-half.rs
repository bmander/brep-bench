{
    let [c, r, d] = dimensions("torus-inner", [6., 2., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::TorusHalf {
            frame: _input,
            major: c,
            minor: r,
            inside: true,
        },
        [0., d],
        Join::Round,
    )
}

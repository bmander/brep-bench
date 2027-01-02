{
    let [r, a, b] = dimensions("hemisphere-skin", [5., 1., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Cap {
            frame: _input,
            radius: r,
            level: 0.,
        },
        [-a, b],
        Join::Round,
    )
}

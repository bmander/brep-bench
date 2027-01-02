{
    let [r] = dimensions("half-ball", [5.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Cap {
            frame: _input,
            radius: r,
            level: 0.,
        },
        [-r, 0.],
        Join::Round,
    )
}

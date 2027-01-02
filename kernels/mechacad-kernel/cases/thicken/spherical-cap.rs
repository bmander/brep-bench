{
    let [r, z, d] = dimensions("cap-skin", [10., 6., 2.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Cap {
            frame: _input,
            radius: r,
            level: z,
        },
        [0., d],
        Join::Round,
    )
}

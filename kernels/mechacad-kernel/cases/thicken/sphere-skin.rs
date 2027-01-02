{
    let [r, d] = dimensions("ball-skin", [5., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Sphere {
            frame: _input,
            radius: r,
        },
        [0., d],
        Join::Round,
    )
}

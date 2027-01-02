{
    let [x, y, r, t] = dimensions("twin-rims", [10., 10., 3., 1.])?;
    use mechacad_kernel::ops::blend::{Region, Run};
    let outline = Run::circle([0., 0.], r)?;
    crate::solid_in::rim(
        _input,
        &outline,
        [0., 2. * t],
        Region::Through {
            low: [-x, -y],
            high: [x, y],
        },
        [t, t],
    )
}

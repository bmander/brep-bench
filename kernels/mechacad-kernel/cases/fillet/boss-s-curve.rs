{
    let [x, y, t, a, f] = dimensions("raised-circle", [20., 20., 4., 5., 2.])?;
    use mechacad_kernel::ops::blend::{Region, Run};
    let outline = Run::circle([0., 0.], a)?;
    crate::solid_in::rim(
        _input,
        &outline,
        [t, t + 2. * f],
        Region::Raised {
            low: [-x, -y],
            high: [x, y],
            floor: 0.,
        },
        [f, f],
    )
}

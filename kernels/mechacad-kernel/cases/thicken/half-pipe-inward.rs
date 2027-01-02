{
    let [r, h, d] = dimensions("half-tube", [5., 10., -2.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Revolved {
            frame: _input,
            ends: [[r, 0.], [r, h]],
            angle: std::f64::consts::PI,
        },
        [d, 0.],
        Join::Round,
    )
}

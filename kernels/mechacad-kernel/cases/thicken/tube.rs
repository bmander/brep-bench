{
    let [r, h, d] = dimensions("tube", [5., 10., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Revolved {
            frame: _input,
            ends: [[r, 0.], [r, h]],
            angle: std::f64::consts::TAU,
        },
        [0., d],
        Join::Round,
    )
}

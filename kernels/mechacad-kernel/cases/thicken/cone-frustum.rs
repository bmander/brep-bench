{
    let [a, b, h, d] = dimensions("cone-skin", [6., 3., 4., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Revolved {
            frame: _input,
            ends: [[a, 0.], [b, h]],
            angle: std::f64::consts::TAU,
        },
        [0., d],
        Join::Round,
    )
}

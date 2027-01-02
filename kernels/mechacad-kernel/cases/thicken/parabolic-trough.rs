{
    let [x, y, w, t] = dimensions("bend-parabolic", [4., 2., 10., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Quadratic {
            frame: _input,
            controls: [[-x, y], [0., -y], [x, y]],
            width: w,
        },
        [0., t],
        Join::Round,
    )
}

{
    let [x, y, w, f, t] = dimensions("bend-out", [10., 10., 8., 2., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Folded {
            frame: _input,
            path: &[[-x, 0., 0.], [f, 0., f], [f, y + f, 0.]],
            carry: mechacad_kernel::ops::Carry::AlongY(w),
        },
        [0., t],
        Join::Round,
    )
}

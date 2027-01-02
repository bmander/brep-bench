{
    let [x, y, w, f, t] = dimensions("bend-in", [10., 10., 8., 2., 3.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Folded {
            frame: _input,
            path: &[[-x, 0., 0.], [f, 0., f], [f, y + f, 0.]],
            carry: mechacad_kernel::ops::Carry::AlongY(w),
        },
        [-t, 0.],
        Join::Round,
    )
}

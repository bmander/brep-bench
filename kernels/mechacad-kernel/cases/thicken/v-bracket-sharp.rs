{
    let [x, y, w, t] = dimensions("vee-sharp", [10., 10., 8., 1.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Folded {
            frame: _input,
            path: &[
                [y / 2., y / 2. * 3_f64.sqrt(), 0.],
                [0., 0., 0.],
                [x, 0., 0.],
            ],
            carry: mechacad_kernel::ops::Carry::AlongY(w),
        },
        [0., t],
        Join::Sharp,
    )
}

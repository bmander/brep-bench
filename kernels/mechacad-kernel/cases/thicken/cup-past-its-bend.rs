{
    let [r, h, f, t] = dimensions("round-vessel", [6., 10., 2., 3.])?;
    use mechacad_kernel::ops::{Join, Sheet};
    crate::solid_in::thicken(
        Sheet::Folded {
            frame: _input,
            path: &[[0., 0., 0.], [r, 0., f], [r, h, 0.]],
            carry: mechacad_kernel::ops::Carry::AroundZ(std::f64::consts::TAU),
        },
        [-t, 0.],
        Join::Round,
    )
}

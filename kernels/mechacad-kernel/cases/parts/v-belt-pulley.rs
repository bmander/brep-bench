{
    let [r, a, b, h, t, root, reach, width] =
        dimensions("turned-vee", [28., 12., 6., 9., 5., 22., 1., 5.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let f = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;

    let turn =
            |q: &[[f64; 2]]| revolve(&Profile::polygon(f, q)?, Axis::Y, std::f64::consts::TAU);
        let blank = turn(&[
            [b, -t - h],
            [a, -t - h],
            [a, -h],
            [r, -h],
            [r, h],
            [a, h],
            [a, t + h],
            [b, t + h],
        ])?;
        let groove = turn(&[[root, 0.], [r + reach, -width], [r + reach, width]])?;
        crate::solid_in::combine(&blank, &groove, mechacad_kernel::Boolean::Cut)
}

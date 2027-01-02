{
    let [r, h, y, b, w, lead, angle, span] =
        dimensions("worm-slot", [32., 6., 40., 10., 2.5, 1., 20., 20.])?;
    use mechacad_kernel::{Placement, ops::Profile};
    let plane = Placement::new([0., y, 0.], [0., 1., 0.], [1., 0., 0.])?;
    let a = lead * std::f64::consts::FRAC_PI_2;
    let t = w * angle.to_radians().tan();
    let tooth = Profile::polygon(
        plane,
        &[
            [b - w, -a - t],
            [b + w, -a + t],
            [b + w, a - t],
            [b - w, a + t],
        ],
    )?;
    _input
        .cylinder_between(r, -h, h)?
        .hob(&tooth, lead, 30, [-span, span])
}

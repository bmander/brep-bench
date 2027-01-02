{
    let [a, b] = dimensions("screwed-sector", [2., 5.])?;
    use mechacad_kernel::ops::{Axis, Motion, Profile, revolve};
    let quarter = std::f64::consts::FRAC_PI_2;
    let half = _input.oriented([0., -1., 0.], [1., 0., 0.])?;
    let section = Profile::polygon(half, &[[a, 0.], [b, 0.], [b, 5.], [a, 5.]])?;
    let sector = revolve(&section, Axis::Y, quarter)?;
    // A unit up per radian, a turn and a half.
    sector.swept(Motion::Screw { rise: [4. * quarter, 0.], turns: [0., 1.5] })
}

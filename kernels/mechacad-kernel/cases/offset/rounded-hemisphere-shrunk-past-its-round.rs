{
    use crate::solid_in::Parallel as _;
    let [r, f, d] = dimensions("round-cap-in", [5., 1., 1.5])?;
    let q = mechacad_kernel::ops::BallSection {
        frame: _input,
        center: 0.,
        radius: r,
        seat: mechacad_kernel::ops::Seat::Plane(0.),
        round: f,
    };
    q.parallel(-d, mechacad_kernel::ops::Join::Round)
}

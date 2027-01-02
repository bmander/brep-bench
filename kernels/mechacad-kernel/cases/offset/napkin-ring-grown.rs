{
    use crate::solid_in::Parallel as _;
    let [r, q, d] = dimensions("pierced-offset", [5., 3., 1.])?;
    let q = mechacad_kernel::ops::BallSection {
        frame: _input,
        center: 0.,
        radius: r,
        seat: mechacad_kernel::ops::Seat::Bore(q),
        round: 0.0,
    };
    q.parallel(d, mechacad_kernel::ops::Join::Round)
}

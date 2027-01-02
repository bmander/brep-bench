{
use crate::solid_in::Wall;
    let [r, f, d] = dimensions("round-cap-wall", [5., 1., 2.])?;
    let q = mechacad_kernel::ops::BallSection {
        frame: _input,
        center: 0.,
        radius: r,
        seat: mechacad_kernel::ops::Seat::Plane(0.),
        round: f,
    };
    q.wall(-d,&[],mechacad_kernel::ops::Join::Round)
}

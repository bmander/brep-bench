{
    use crate::solid_in::Parallel as _;
    let [r, z, x, h, f, d] = dimensions("crown-grown", [3., 1., 8., 2., 1.5, 3.])?;
    let q = mechacad_kernel::ops::BallSection {
        frame: _input,
        center: z,
        radius: r,
        seat: mechacad_kernel::ops::Seat::Plate {
            radius: x,
            levels: [-h, 0.],
        },
        round: f,
    };
    q.parallel(d, mechacad_kernel::ops::Join::Round)
}

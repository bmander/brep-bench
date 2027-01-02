{
    use crate::solid_in::Parallel as _;
    let [x, y, r, h, f, d] = dimensions("straight-base", [8., 4., 3., 8., 2., 3.])?;
    let q = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[x, -y, 0.], [x, 0., 0.], [r, 0., f], [r, h, 0.]],
    };
    q.parallel(d, mechacad_kernel::ops::Join::Round)
}

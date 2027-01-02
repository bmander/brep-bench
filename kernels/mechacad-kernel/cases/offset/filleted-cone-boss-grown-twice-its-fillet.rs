{
    use crate::solid_in::Parallel as _;
    let [x, y, r, t, h, f, d] = dimensions("tapered-base", [8., 2., 4., 1., 6., 1.5, 3.])?;
    let q = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[x, -y, 0.], [x, 0., 0.], [r, 0., f], [t, h, 0.]],
    };
    q.parallel(d, mechacad_kernel::ops::Join::Round)
}

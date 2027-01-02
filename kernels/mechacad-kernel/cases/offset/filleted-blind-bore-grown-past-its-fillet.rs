{
    use crate::solid_in::Parallel as _;
    let [x, y, r, z, f, d] = dimensions("round-pocket", [10., 8., 5., 2., 2., 3.])?;
    let q = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[x, 0., 0.], [x, y, 0.], [r, y, 0.], [r, z, f]],
    };
    q.parallel(d, mechacad_kernel::ops::Join::Round)
}

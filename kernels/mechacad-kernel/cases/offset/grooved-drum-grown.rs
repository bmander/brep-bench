{
    use crate::solid_in::Parallel as _;
    let [r, q, h, a, d] = dimensions("grooved-roll", [10., 7., 10., 0.8, 1.])?;
    let q = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[
            [r, 0.0, 0.0],
            [r, h / 2. - a, 0.0],
            [q, h / 2. - a, 0.0],
            [q, h / 2. + a, 0.0],
            [r, h / 2. + a, 0.0],
            [r, h, 0.0],
        ],
    };
    q.parallel(d, mechacad_kernel::ops::Join::Round)
}

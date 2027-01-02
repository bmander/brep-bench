{
    use crate::solid_in::Parallel as _;
    let [r, q, h, f, d] = dimensions("taper-top", [6., 3., 6., 1.5, 2.0])?;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., 0.], [q, h, f]],
    };
    section.parallel(-d, mechacad_kernel::ops::Join::Round)
}

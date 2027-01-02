{
    use crate::solid_in::Parallel as _;
    let [r, h, q, z, f, d] = dimensions("turned-stem", [5., 6., 2., 4., 1., 2.0])?;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., 0.], [r, h, f], [q, h + z, 0.]],
    };
    section.parallel(-d, mechacad_kernel::ops::Join::Round)
}

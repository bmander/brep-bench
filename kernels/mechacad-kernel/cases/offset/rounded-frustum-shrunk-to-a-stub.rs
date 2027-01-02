{
    use crate::solid_in::Parallel as _;
    let [r, q, h, f, d] = dimensions("filleted-taper", [6., 3., 6., 1.5, 2.5])?;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., f], [q, h, f]],
    };
    section.parallel(-d, mechacad_kernel::ops::Join::Round)
}

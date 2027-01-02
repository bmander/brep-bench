{
    use crate::solid_in::Parallel as _;
    let [r, h, f, d] = dimensions("filleted-puck", [6., 10., 2., 3.0])?;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., f], [r, h, f]],
    };
    section.parallel(-d, mechacad_kernel::ops::Join::Round)
}

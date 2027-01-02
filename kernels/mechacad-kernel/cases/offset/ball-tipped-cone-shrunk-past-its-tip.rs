{
    use crate::solid_in::Parallel as _;
    let [r, h, f, d] = dimensions("cone-tip", [6., 12., 1., 1.5])?;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., 0.], [0., h, f]],
    };
    section.parallel(-d, mechacad_kernel::ops::Join::Round)
}

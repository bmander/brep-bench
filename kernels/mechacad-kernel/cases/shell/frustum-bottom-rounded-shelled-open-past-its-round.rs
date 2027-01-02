{
use crate::solid_in::Wall;
    let [r, q, h, f, d] = dimensions("filleted-taper-open", [6., 3., 6., 1.5, 2.0])?;
    use mechacad_kernel::ops::Opening;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., f], [q, h, 0.]],
    };
    section.wall(-d, &[Opening::Top],mechacad_kernel::ops::Join::Round)
}

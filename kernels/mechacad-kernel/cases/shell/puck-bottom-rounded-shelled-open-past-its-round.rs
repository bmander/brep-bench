{
use crate::solid_in::Wall;
    let [r, h, f, d] = dimensions("filleted-puck-open", [6., 10., 2., 3.0])?;
    use mechacad_kernel::ops::Opening;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., f], [r, h, 0.]],
    };
    section.wall(-d, &[Opening::Top],mechacad_kernel::ops::Join::Round)
}

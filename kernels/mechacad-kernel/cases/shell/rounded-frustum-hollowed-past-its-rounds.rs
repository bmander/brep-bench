{
use crate::solid_in::Wall;
    let [r, q, h, f, d] = dimensions("filleted-taper-shell", [6., 3., 6., 1.5, 2.0])?;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., f], [q, h, f]],
    };
    section.wall(-d, &[],mechacad_kernel::ops::Join::Round)
}

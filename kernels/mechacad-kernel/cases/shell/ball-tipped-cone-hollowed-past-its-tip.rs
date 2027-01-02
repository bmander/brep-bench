{
use crate::solid_in::Wall;
    let [r, h, f, d] = dimensions("cone-tip-shell", [6., 12., 1., 1.5])?;
    let section = mechacad_kernel::ops::Turned {
        frame: _input,
        stations: &[[r, 0., 0.], [0., h, f]],
    };
    section.wall(-d, &[],mechacad_kernel::ops::Join::Round)
}

{
    use crate::solid_in::Wall;
    use mechacad_kernel::ops::{Join, Opening};
    let [open] = drawn([("open", 1.)])?;
    let [x, y, h, t] = parameters("open-block", [
        ("length", 10.), ("width", 8.), ("height", 6.), ("thickness", 1.),
    ])?;
    let faces = [Opening::Top, Opening::Front, Opening::Right, Opening::Back, Opening::Left];
    _input.block(x, y, h)?.wall(-t, &faces[..open as usize], Join::Round)
}

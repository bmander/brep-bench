{
    use mechacad_kernel::{Boolean, FaceSet};
    let [x, y, h, tilt, turn, r, u, v] = parameters("aslant-hole-deleted", [
        ("length", 20.), ("width", 10.), ("height", 10.), ("tilt", 0.),
        ("turn", 0.), ("radius", 3.), ("x", 10.), ("y", 5.),
    ])?;
    let drill = crate::pick::drill(_input, [u, v, h / 2.], h, [tilt, turn], r)?;
    let block = crate::solid_in::combine(&_input.block(x, y, h)?, &drill, Boolean::Cut)?;
    crate::solid_in::delete_faces(block, |part| FaceSet::curved(part))
}

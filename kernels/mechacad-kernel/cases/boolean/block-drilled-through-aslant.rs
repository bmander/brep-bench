{
    let [x, y, h, tilt, turn, r, u, v] = parameters("aslant-bore", [
        ("length", 10.), ("width", 10.), ("height", 10.), ("tilt", 0.),
        ("turn", 0.), ("radius", 3.), ("x", 5.), ("y", 5.),
    ])?;
    let stock = _input.block(x, y, h)?;
    let drill = crate::pick::drill(_input, [u, v, h / 2.], h, [tilt, turn], r)?;
    crate::solid_in::combine(&stock, &drill, mechacad_kernel::Boolean::Cut)
}

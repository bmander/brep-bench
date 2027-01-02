{
    let [x, y, z, d, lean, turn] = parameters("box-slid", [
        ("length", 10.), ("width", 6.), ("height", 4.), ("distance", 9.899494936611665),
        ("lean", 72.35936908636698), ("turn", 32.005383208083494),
    ])?;
    let ([s, c], [sin, cos]) = (crate::pick::degrees(lean), crate::pick::degrees(turn));
    let way = [d * s * cos, d * s * sin, d * c];
    _input.block(x, y, z)?.swept(mechacad_kernel::ops::Motion::Translate(way))
}

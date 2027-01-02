{
    let [x, y, z, u, v, w] = dimensions("slid-solid", [10., 6., 4., 8., 5., 3.])?;
    use mechacad_kernel::ops::Motion;
    let tool = _input.block(x, y, z)?;

    tool.swept(Motion::Translate([u, v, w]))
}

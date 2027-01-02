{
    let [x, y, z, u, v] = dimensions("slid-brick", [10., 6., 4., 8., 5.])?;
    use mechacad_kernel::ops::Motion;
    let tool = _input.block(x, y, z)?;

    tool.swept(Motion::Translate([u, v, 0.]))
}

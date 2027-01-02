{
    let [x, y, u, v, r] = dimensions("planar-square", [16., 12., 6., 8., 10.])?;
    // The middle edge squares to the complex product of the end edges.
    let dy = ((x.hypot(y) * u.hypot(v) + x * u + y * v) / 2.).sqrt();
    let dx = (x * v - y * u) / (2. * dy);
    _input.sweep_cubic(
        [
            [0.; 3],
            [x, y, 0.],
            [x + dx, y + dy, 0.],
            [x + dx - u, y + dy + v, 0.],
        ],
        mechacad_kernel::ops::Section::Rectangle([r, r]),
    )
}

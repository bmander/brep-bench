{
    let [c, r, h, a] = dimensions("diamond-orbit", [6., 2., 3., 90.])?;
    use mechacad_kernel::ops::Motion;
    let tool = _input.extrude(&[[c - r, 0.], [c, r], [c + r, 0.], [c, -r]], h)?;
    tool.swept(Motion::Rotate {
        origin: [0.; 3],
        axis: [0., 0., 1.],
        angle: a.to_radians(),
    })
}

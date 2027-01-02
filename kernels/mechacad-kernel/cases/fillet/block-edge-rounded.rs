{
    use mechacad_kernel::ops::blend::Blend;
    let [x, y, h, radius] = parameters("edge-rounded", [
        ("length", 10.), ("width", 10.), ("height", 10.), ("round", 2.),
    ])?;
    let outline = [[0., 0.], [x, 0.], [x, y], [0., y]];
    crate::solid_in::rails(_input, &outline, h, &[[x, y]], Blend::Round { radius })
}

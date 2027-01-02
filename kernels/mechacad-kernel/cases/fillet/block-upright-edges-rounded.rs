{
    use mechacad_kernel::ops::blend::Blend;
    let [count] = drawn([("count", 1.)])?;
    let [x, y, h, radius] = parameters("edge-rounded", [
        ("length", 10.), ("width", 10.), ("height", 10.), ("round", 2.),
    ])?;
    let outline = [[0., 0.], [x, 0.], [x, y], [0., y]];
    let edges = [[x, y], [0., y], [0., 0.], [x, 0.]];
    crate::solid_in::rails(_input, &outline, h, &edges[..count as usize], Blend::Round { radius })
}

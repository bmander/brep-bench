{
    let p = dimensions(
        "bezier-graph",
        [
            20., 20., 4., 6., 7., 5., 6., 14., 12., 7., 5., 13., 16., 8., 3., 6., 8., 6.,
        ],
    )?;
    let net = include!("../../src/dome.rs");
    _input.height_field(0., net)
}

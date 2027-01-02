{
    let p = dimensions(
        "clipped-patch",
        [
            20., 20., 4., 6., 7., 5., 6., 14., 12., 7., 5., 13., 16., 8., 3., 6., 8., 6., 4., 2.,
        ],
    )?;
    let net = include!("../../src/dome.rs");
    let roof = _input.height_field(0., net)?;
    mechacad_kernel::boolean(
        &roof,
        _input.half_space([0., 0., p[18]], [-1., 0., p[19]])?,
        mechacad_kernel::Boolean::Common,
    )
}

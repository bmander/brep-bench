{
    let p = dimensions(
        "pierced-patch",
        [
            20., 20., 4., 6., 7., 5., 6., 14., 12., 7., 5., 13., 16., 8., 3., 6., 8., 6., 3., 12.,
            8., 18.,
        ],
    )?;
    let net = include!("../../src/dome.rs");
    let roof = _input.height_field(0., net)?;
    let bit = _input.cylinder_between(p[18], -1., p[21])?;
    mechacad_kernel::boolean(
        &roof,
        _input.locate([p[19], p[20], 0.], &bit)?,
        mechacad_kernel::Boolean::Cut,
    )
}

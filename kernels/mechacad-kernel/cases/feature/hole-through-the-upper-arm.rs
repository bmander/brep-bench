{
    let [x, y, a, b, h, p, r] = dimensions("first-arm", [40., 30., 6., 6., 20., 28., 4.])?;
    use mechacad_kernel::ops::{Profile, extrude};
    let frame = _input
        .at([0., h / 2., 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;
    let profile = Profile::polygon(
        frame,
        &[
            [0., 0.],
            [x, 0.],
            [x, b],
            [a, b],
            [a, y - b],
            [x, y - b],
            [x, y],
            [0., y],
        ],
    )?;
    let stock = extrude(&profile, [0., 0., h])?;
    let raw = crate::solid_in::model(stock)?;
        let solid = mechacad_kernel::Solid::try_from(&raw)?;
        solid.drill_next([p, y, h / 2.], [0., -1., 0.], r)
}

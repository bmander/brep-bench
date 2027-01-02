{
    let [x, y, w, t, h, a] = dimensions("draft-tee", [20., 16., 4., 6., 8., 45.])?;
    use mechacad_kernel::ops::Draft;
    let profile = [
        [0., 0.],
        [x, 0.],
        [x, w],
        [(x + t) / 2., w],
        [(x + t) / 2., y],
        [(x - t) / 2., y],
        [(x - t) / 2., w],
        [0., w],
    ];
    let law = Draft {
        neutral: 0.,
        angle: a.to_radians(),
    };
    let section = mechacad_kernel::ops::Profile::polygon(_input, &profile)?;
    let stock = mechacad_kernel::ops::extrude(&section, [0., 0., h])?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

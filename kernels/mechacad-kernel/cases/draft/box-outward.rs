{
    let [x, y, h, a] = dimensions("draft-box", [20., 12., 10., -5.])?;
    use mechacad_kernel::ops::Draft;
    let profile = [[0., 0.], [x, 0.], [x, y], [0., y]];
    let law = Draft {
        neutral: 0.,
        angle: a.to_radians(),
    };
    let section = mechacad_kernel::ops::Profile::polygon(_input, &profile)?;
    let stock = mechacad_kernel::ops::extrude(&section, [0., 0., h])?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

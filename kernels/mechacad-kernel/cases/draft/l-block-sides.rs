{
    let [x, y, w, h, a] = dimensions("draft-elbow", [30., 25., 10., 12., 6.])?;
    use mechacad_kernel::ops::Draft;
    let profile = [[0., 0.], [x, 0.], [x, w], [w, w], [w, y], [0., y]];
    let law = Draft {
        neutral: 0.,
        angle: a.to_radians(),
    };
    let section = mechacad_kernel::ops::Profile::polygon(_input, &profile)?;
    let stock = mechacad_kernel::ops::extrude(&section, [0., 0., h])?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

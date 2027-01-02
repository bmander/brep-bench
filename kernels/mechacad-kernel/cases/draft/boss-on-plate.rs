{
    let [x, y, z, h, r, a] = dimensions("draft-post", [20., 20., 5., 12., 8., 4.])?;
    use mechacad_kernel::ops::Draft;
    use mechacad_kernel::ops::blend::{Region, Run};
    let profile = Run::circle([0., 0.], r)?;
    let law = Draft {
        neutral: z,
        angle: a.to_radians(),
    };
    let stock = _input.extrude_chain(
        &profile,
        [z, z + h],
        Region::Raised {
            low: [-x, -y],
            high: [x, y],
            floor: 0.,
        },
    )?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

{
    let [x, y, h, r, a] = dimensions("draft-bore", [15., 15., 20., 6., 3.])?;
    use mechacad_kernel::ops::Draft;
    use mechacad_kernel::ops::blend::{Region, Run};
    let profile = Run::circle([0.; 2], r)?;
    let law = Draft {
        neutral: 0.,
        angle: a.to_radians(),
    };
    let stock = _input.extrude_chain(
        &profile,
        [0., h],
        Region::Through {
            low: [-x, -y],
            high: [x, y],
        },
    )?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

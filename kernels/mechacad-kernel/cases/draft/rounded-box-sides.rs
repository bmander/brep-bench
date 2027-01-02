{
    let [x, y, r, h, a] = dimensions("draft-rounded", [30., 20., 4., 10., 5.])?;
    use mechacad_kernel::ops::Draft;
    use mechacad_kernel::ops::blend::{Region, Run};
    let profile = Run::rounded(&[([0., 0.], r), ([x, 0.], r), ([x, y], r), ([0., y], r)])?;
    let law = Draft {
        neutral: 0.,
        angle: a.to_radians(),
    };
    let stock = _input.extrude_chain(&profile, [0., h], Region::Prism)?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

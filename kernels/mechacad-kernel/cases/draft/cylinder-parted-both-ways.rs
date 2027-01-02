{
    let [r, h, a] = dimensions("draft-parted", [10., 10., 3.])?;
    use mechacad_kernel::ops::Draft;
    use mechacad_kernel::ops::blend::{Region, Run};
    let profile = Run::circle([0.; 2], r)?;
    let law = Draft {
        neutral: h,
        angle: a.to_radians(),
    };
    let stock = _input.extrude_chain(&profile, [0., 2. * h], Region::Prism)?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law.both_sides())
}

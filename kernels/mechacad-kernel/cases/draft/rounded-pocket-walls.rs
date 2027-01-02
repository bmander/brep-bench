{
    let [x, y, u, v, z, h, r, a] = dimensions("draft-pocket", [40., 30., 8., 8., 5., 10., 4., 5.])?;
    use mechacad_kernel::ops::Draft;
    use mechacad_kernel::ops::blend::{Region, Run};
    let profile = Run::rounded(&[
        ([u, v], r),
        ([x - u, v], r),
        ([x - u, y - v], r),
        ([u, y - v], r),
    ])?;
    let law = Draft {
        neutral: z,
        angle: a.to_radians(),
    };
    let stock = _input.extrude_chain(
        &profile,
        [z, z + h],
        Region::Pocket {
            low: [0.; 2],
            high: [x, y],
            floor: 0.,
        },
    )?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

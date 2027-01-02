{
    let [x, y, u, v, z, h, a] = dimensions("draft-pocket", [40., 30., 8., 8., 5., 10., 5.])?;
    use mechacad_kernel::ops::Draft;
    let profile = [[u, v], [x - u, v], [x - u, y - v], [u, y - v]];
    let law = Draft {
        neutral: z,
        angle: a.to_radians(),
    };
    use mechacad_kernel::ops::{Profile, relief};
    let plate = Profile::polygon(_input, &[[0., 0.], [x, 0.], [x, y], [0., y]])?;
    let recess = Profile::polygon(_input, &profile)?;
    let stock = relief(&plate, [0., z + h], &[(0, &recess, z)])?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(mechacad_kernel::FaceSet::between_caps(&part)?, law)
}

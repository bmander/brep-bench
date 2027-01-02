{
    let [x, y, h, r, a] = dimensions("draft-drilled", [30., 20., 20., 4., 8.])?;
    use mechacad_kernel::ops::Draft;
    use mechacad_kernel::{Boolean, boolean};
    let law = Draft {
        neutral: 0.,
        angle: a.to_radians(),
    };
    let blank = _input.block_between([0.; 3], [x, y, h])?;
    let axis = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let tool = mechacad_kernel::Placement::IDENTITY.cylinder_between(r, -1., x + 1.)?;
    let stock = boolean(
        &blank,
        axis.locate([y / 2., h / 2., 0.], &tool)?,
        Boolean::Cut,
    )?;
    let part = crate::solid_in::model(stock)?;
    part.draft_faces(
        mechacad_kernel::FaceSet::by_normal(&part, &[[1., 0., 0.], [-1., 0., 0.]])?,
        law,
    )
}

{
    let [t, q, r, b, h, angle] = dimensions("lobed-draft", [33.1, 15.9, 4., 3., 12., 2.])?;
    use mechacad_kernel::ops::Draft;
    use mechacad_kernel::ops::blend::{Carrier::*, Region, Run};

    let d = q / 2f64.sqrt();
    let guide = Run::tangent(&[
        Circle([t, 0.], r),
        Tangent,
        Circle([d, d], -b),
        Tangent,
        Circle([0., t], r),
        Tangent,
        Circle([-d, d], -b),
        Tangent,
        Circle([-t, 0.], r),
        Tangent,
        Circle([-d, -d], -b),
        Tangent,
        Circle([0., -t], r),
        Tangent,
        Circle([d, -d], -b),
        Tangent,
    ])?;
    let f = _input.in_axes([1., 0., 0.], [0., 0., -1.])?;
    let blank = f.extrude_chain(&guide, [0., h], Region::Prism)?;
    let part = crate::solid_in::model(blank)?;
    part.draft_faces(
        mechacad_kernel::FaceSet::between_caps(&part)?,
        Draft {
            neutral: 0.,
            angle: angle.to_radians(),
        },
    )
}

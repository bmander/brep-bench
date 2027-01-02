{
    let [r, q, t, s, e] = dimensions("shoulder-to-groove", [10., 6., 2., 4., 10.])?;
    use mechacad_kernel::{Boolean, FaceSet, ops::FaceMove};
    let shaft = _input.cylinder_between(r, -e, s)?;
    let end = _input.cylinder_between(q, s, e)?;
    let shaft = crate::solid_in::combine(&shaft, &end, Boolean::Union)?;
    let shaft = crate::solid_in::combine(&shaft, &_input.torus(r, t)?, Boolean::Cut)?;
    let part = crate::solid_in::model(shaft)?;
    let shoulder = FaceSet::new([crate::pick::flat(&part, [0., 0., 1.], s)?]);
    part.move_faces(shoulder, FaceMove::Extend(-s))
}

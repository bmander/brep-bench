{
    let [c, r, d] = dimensions("half-ring-grown", [10., 4., 2.])?;
    use mechacad_kernel::{Boolean, FaceSet, ops::FaceMove};
    let below = _input.half_space([0., 0., 0.], [0., 0., 1.])?;
    let half = crate::solid_in::combine(&_input.torus(c, r)?, below, Boolean::Cut)?;
    let part = crate::solid_in::model(half)?;
    let flat = FaceSet::by_normal(&part, &[[0., 0., -1.]])?;
    part.move_faces(flat, FaceMove::Extend(d))
}

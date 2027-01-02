{
    let [x, y, h, u, r, by] = dimensions("end-into-hole", [40., 30., 10., 30., 5., 12.])?;
    use mechacad_kernel::{Boolean, FaceSet, ops::FaceMove};
    let hole = _input.at([u, y / 2., 0.])?.cylinder_between(r, -1., h + 1.)?;
    let block = crate::solid_in::combine(&_input.block(x, y, h)?, &hole, Boolean::Cut)?;
    let part = crate::solid_in::model(block)?;
    let end = FaceSet::by_normal(&part, &[[1., 0., 0.]])?;
    part.move_faces(end, FaceMove::Extend(-by))
}

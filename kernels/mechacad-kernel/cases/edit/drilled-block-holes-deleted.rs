{
    use mechacad_kernel::{Boolean, FaceSet, ssi::Surface};
    let [count, deleted, pitch] = drawn([("count", 1.), ("deleted", 1.), ("pitch", 8.)])?;
    let [x, y, h, r] = parameters("hole-deleted", [
        ("length", 20.), ("width", 10.), ("height", 10.), ("radius", 3.),
    ])?;
    let place = |k: usize| x / 2. + (k as f64 - (count - 1.) / 2.) * pitch;
    let mut block = _input.block(x, y, h)?;
    for k in 0..count as usize {
        let drill = _input.at([place(k), y / 2., 0.])?.cylinder_between(r, -1., h + 1.)?;
        block = crate::solid_in::combine(&block, &drill, Boolean::Cut)?;
    }
    let end = place(deleted as usize) - pitch / 2.;
    crate::solid_in::delete_faces(block, |part| {
        Ok(FaceSet::new(part.faces().filter(|f| {
            matches!(f.surface(), Some(Surface::Cylinder { origin, .. }) if origin[0] < end)
        })))
    })
}

{
    let [c, r, q, far] = dimensions("ring-boss-deleted", [15., 4., 2., 24.])?;
    use mechacad_kernel::{Boolean, FaceSet, ssi::Surface};
    let boss = _input.oriented([1., 0., 0.], [0., 1., 0.])?.cylinder_between(q, c, far)?;
    let ring = crate::solid_in::combine(&_input.torus(c, r)?, &boss, Boolean::Union)?;
    crate::solid_in::delete_faces(ring, |part| {
        Ok(FaceSet::new(part.faces().filter(|f| {
            matches!(f.surface(), Some(Surface::Cylinder { .. } | Surface::Plane { .. }))
        })))
    })
}

{
    let [x, y, h, r, t] = dimensions("raise-drilled", [40., 30., 10., 5., 6.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let outline = Profile::polygon(_input, &[[0., 0.], [x, 0.], [x, y], [0., y]])?;
    let holes = [Profile::disk_at(_input, [x / 2., y / 2.], r)?];
    let stock = sweep(&outline, &holes, Path::Line { length: h })?;
    crate::solid_in::move_faces(
        stock,
        |part| mechacad_kernel::FaceSet::end_plane(part, mechacad_kernel::ops::Opening::Top),
        mechacad_kernel::ops::FaceMove::Extend(t),
    )
}

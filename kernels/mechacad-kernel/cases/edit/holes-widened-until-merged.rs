{
    let [x, y, h, w, r, d] = dimensions("pair-widen", [40., 30., 8., 5., 3., 3.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let outline = Profile::polygon(_input, &[[0., 0.], [x, 0.], [x, y], [0., y]])?;
    let holes = [
        Profile::disk_at(_input, [x / 2. - w, y / 2.], r)?,
        Profile::disk_at(_input, [x / 2. + w, y / 2.], r)?,
    ];
    let stock = sweep(&outline, &holes, Path::Line { length: h })?;
    crate::solid_in::move_faces(
        stock,
        |part| mechacad_kernel::FaceSet::inner_cylinders(part, |_, radius| radius == r),
        mechacad_kernel::ops::FaceMove::Radial(d),
    )
}

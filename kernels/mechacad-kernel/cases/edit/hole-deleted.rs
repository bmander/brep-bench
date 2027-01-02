{
    let [x, y, h, r] = dimensions("plug-hole", [20., 10., 10., 3.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let outline = Profile::polygon(_input, &[[0., 0.], [x, 0.], [x, y], [0., y]])?;
    let holes = [Profile::disk_at(_input, [x / 2., y / 2.], r)?];
    let stock = sweep(&outline, &holes, Path::Line { length: h })?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::inner_cylinders(part, |_, radius| radius == r)
    })
}

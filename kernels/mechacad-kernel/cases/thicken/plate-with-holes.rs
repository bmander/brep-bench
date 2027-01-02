{
    let [x, y, d, r, t] = dimensions("two-bores", [10., 10., 5., 3., 1.])?;
    use mechacad_kernel::ops::{Join, Profile, Sheet};
    let p = Profile::rectangle(_input, [x, y])?;
    let holes = [
        Profile::disk_at(_input, [-d, 0.], r)?,
        Profile::disk_at(_input, [d, 0.], r)?,
    ];
    crate::solid_in::thicken(
        Sheet::Plane {
            outer: &p,
            holes: &holes,
        },
        [-t, t],
        Join::Round,
    )
}

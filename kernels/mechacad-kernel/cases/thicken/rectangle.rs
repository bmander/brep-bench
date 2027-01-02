{
    let [x, y, h] = dimensions("block", [10., 8., 2.])?;
    use mechacad_kernel::ops::{Join, Profile, Sheet};
    let p = Profile::polygon(_input, &[[0., 0.], [x, 0.], [x, y], [0., y]])?;
    crate::solid_in::thicken(
        Sheet::Plane {
            outer: &p,
            holes: &[],
        },
        [0., h],
        Join::Round,
    )
}

{
    let [r, c, a] = [2., 10., 350.];
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let outer = Profile::disk(_input, r)?;
    sweep(
        &outer,
        &[],
        Path::Arc {
            radius: c,
            angle: a.to_radians(),
        },
    )
}

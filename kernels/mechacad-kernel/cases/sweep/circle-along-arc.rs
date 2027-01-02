{
    let [r, c, a] = dimensions("arc-disk", [2., 10., 90.])?;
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

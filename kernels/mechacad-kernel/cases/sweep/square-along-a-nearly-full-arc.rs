{
    let [r, c, a] = dimensions("arc-square", [1., 10., 350.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let outer = Profile::rectangle(_input, [r; 2])?;
    sweep(
        &outer,
        &[],
        Path::Arc {
            radius: c,
            angle: a.to_radians(),
        },
    )
}

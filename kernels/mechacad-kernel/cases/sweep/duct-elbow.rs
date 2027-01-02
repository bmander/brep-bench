{
    let [r, q, c, a] = dimensions("arc-duct", [9., 7., 30., 90.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let outer = Profile::rectangle(_input, [r; 2])?;
    sweep(
        &outer,
        &[Profile::rectangle(_input, [q; 2])?],
        Path::Arc {
            radius: c,
            angle: a.to_radians(),
        },
    )
}

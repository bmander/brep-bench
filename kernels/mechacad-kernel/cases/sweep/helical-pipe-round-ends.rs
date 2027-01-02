{
    let [r, c, p] = dimensions("helix-rounded", [1., 10., 5.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let disk = Profile::disk(_input, r)?;
    sweep(
        &disk,
        &[],
        Path::Helix {
            radius: c,
            pitch: p,
            turns: 3.,
            round_ends: true,
        },
    )
}

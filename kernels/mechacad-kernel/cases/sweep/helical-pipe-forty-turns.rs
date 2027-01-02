{
    let [r, c, p] = dimensions("helix-long", [1., 10., 5.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let disk = Profile::disk(_input, r)?;
    sweep(
        &disk,
        &[],
        Path::Helix {
            radius: c,
            pitch: p,
            turns: 40.,
            round_ends: false,
        },
    )
}

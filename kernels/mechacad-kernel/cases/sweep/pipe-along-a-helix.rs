{
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let [radius, pitch, turns, section] = parameters("helix-pipe", [
        ("radius", 10.), ("pitch", 5.), ("turns", 3.), ("section", 1.),
    ])?;
    let disk = Profile::disk(_input, section)?;
    sweep(&disk, &[], Path::Helix { radius, pitch, turns, round_ends: false })
}

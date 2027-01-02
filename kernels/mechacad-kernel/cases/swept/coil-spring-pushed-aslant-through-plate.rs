{
    let [x, y, h, z, a, r, pitch, u, v, w] =
        dimensions("lean-coil", [15., 15., 4., 12., 2., 0.4, 1.5, 3., 1., 18.])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Motion, Path, Profile, sweep},
    };
    let stock = _input.block_between([-x, -y, 0.], [x, y, h])?;
    let disk = Profile::disk(Placement::IDENTITY.at([0., 0., -z])?, r)?;
    let spring = sweep(
        &disk,
        &[],
        Path::Helix {
            radius: a,
            pitch,
            turns: 3.,
            round_ends: true,
        },
    )?;
    boolean(
        &stock,
        Operand::Swept(&spring, Motion::Translate([u, v, w])),
        Boolean::Cut,
    )
}

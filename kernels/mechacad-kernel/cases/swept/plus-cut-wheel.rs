{
    let [r, z, h, orbit, t, a, b, speed] =
        dimensions("cross-planet", [40., 2., 6., 50., 10., 30., 4., 1.5])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Motion, Profile, extrude},
    };
    let stock = _input
        .at([-orbit, 0., 0.])?
        .cylinder_between(r, -z - h, -z)?;
    let frame = Placement::IDENTITY.at([orbit, 0., -t])?;
    let arms = Profile::polygon(
        frame,
        &[
            [a, -b],
            [a, b],
            [b, b],
            [b, a],
            [-b, a],
            [-b, b],
            [-a, b],
            [-a, -b],
            [-b, -b],
            [-b, -a],
            [b, -a],
            [b, -b],
        ],
    )?;
    let tool = extrude(&arms, [0., 0., t])?;
    let travel = Motion::Planet {
        orbit,
        relative_turns: speed,
    };
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&travel)),
        Boolean::Cut,
    )
}

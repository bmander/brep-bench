{
    let [c0, w0, z0, sector, start, sweep, length, side, height] =
        dimensions("sector-bar", [10., 2., 1., 60., 140., 30., 1., 0.5, 0.6])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(
        plane,
        &[[c0 - w0, -z0], [c0 + w0, -z0], [c0 + w0, z0], [c0 - w0, z0]],
    )?;
    let stock = revolve(&blank, Axis::Y, sector.to_radians())?;
    let tool =
        Placement::IDENTITY.block_between([c0, -side, -height], [c0 + length, side, height])?;
    let motion = Motion::TurnInterval([-start.to_radians(), sweep.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

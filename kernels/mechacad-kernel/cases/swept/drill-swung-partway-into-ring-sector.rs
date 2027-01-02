{
    let [c0, w0, z0, sector, start, sweep, r, depth, length, angle] = dimensions(
        "sector-drill",
        [10., 2., 1., 60., 140., 30., 1., 0.8, 3., 59.],
    )?;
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
    let pose = Placement::new([c0, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    let h = -depth + r / angle.to_radians().tan();
    let q = Profile::polygon(
        Placement::IDENTITY,
        &[[0., -depth], [r, h], [r, length], [0., length]],
    )?;
    let tool = revolve(&q, Axis::Y, std::f64::consts::TAU)?.placed(pose)?;
    let motion = Motion::TurnInterval([-start.to_radians(), sweep.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

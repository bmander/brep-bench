{
    let [c0, w0, z0, sector, start, sweep, r, h] =
        dimensions("sector-half", [10., 2., 1., 60., 140., 30., 1., 0.5])?;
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

    use mechacad_kernel::ops::{Segment, extrude};

    let arc = Segment::circular_arc([0., 0.], [-r, 0.], std::f64::consts::PI)?;
    let q = Profile::new(
        Placement::IDENTITY,
        vec![arc, Segment::line([r, 0.], [-r, 0.])],
    )?;
    let tool = extrude(&q, [0., 0., 2. * h])?.placed(Placement::new(
        [c0, 0., -h],
        [1., 0., 0.],
        [0., 1., 0.],
    )?)?;
    let motion = Motion::TurnInterval([-start.to_radians(), sweep.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

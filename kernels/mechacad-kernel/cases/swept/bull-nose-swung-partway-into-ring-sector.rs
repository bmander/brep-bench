{
    let [c0, w0, z0, sector, start, sweep, r, f, h] =
        dimensions("sector-round", [10., 2., 1., 60., 140., 30., 1., 0.3, 0.5])?;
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
    let (foot, bottom, top) = (r - f, -h, h);
    let tip = [r, f - h];
    let arc = mechacad_kernel::ops::Segment::conic(
        [[foot, bottom], [r, bottom], tip],
        std::f64::consts::FRAC_1_SQRT_2,
    );
    let mut edges = vec![
        arc,
        mechacad_kernel::ops::Segment::line(tip, [r, top]),
        mechacad_kernel::ops::Segment::line([r, top], [0., top]),
        mechacad_kernel::ops::Segment::line([0., top], [0., bottom]),
    ];
    edges.insert(
        0,
        mechacad_kernel::ops::Segment::line([0., bottom], [foot, bottom]),
    );
    let q = Profile::new(Placement::IDENTITY, edges)?;
    let tool = revolve(&q, Axis::Y, std::f64::consts::TAU)?.placed(pose)?;
    let motion = Motion::TurnInterval([-start.to_radians(), sweep.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

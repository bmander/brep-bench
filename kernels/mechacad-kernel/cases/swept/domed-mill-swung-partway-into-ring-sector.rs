{
    let [c0, w0, z0, sector, start, sweep, r, ball, depth, length] =
        dimensions("sector-cap", [10., 2., 1., 60., 140., 30., 1., 2., 0.8, 3.])?;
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
    let (bottom, top) = (-depth, length);
    let tip = [r, ball - depth - ((ball - r) * (ball + r)).sqrt()];
    let arc = mechacad_kernel::ops::Segment::conic(
        [
            [0., bottom],
            [ball * r / (ball + ((ball - r) * (ball + r)).sqrt()), bottom],
            tip,
        ],
        ((r / ball).asin() / 2.).cos(),
    );
    let edges = vec![
        arc,
        mechacad_kernel::ops::Segment::line(tip, [r, top]),
        mechacad_kernel::ops::Segment::line([r, top], [0., top]),
        mechacad_kernel::ops::Segment::line([0., top], [0., bottom]),
    ];
    let q = Profile::new(Placement::IDENTITY, edges)?;
    let tool = revolve(&q, Axis::Y, std::f64::consts::TAU)?.placed(pose)?;
    let motion = Motion::TurnInterval([-start.to_radians(), sweep.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

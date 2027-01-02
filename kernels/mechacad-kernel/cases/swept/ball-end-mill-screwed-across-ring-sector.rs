{
    let [c0, w0, z0, sector, start, sweep, r, upper, depth, pitch] = dimensions(
        "sector-hemisphere",
        [10., 2., 2., 60., 30., 90., 1., 3., 0.25, 3.],
    )?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, Segment, revolve},
    };
    let (s, c) = (-sector / 2.).to_radians().sin_cos();
    let plane = _input
        .oriented([0., 0., 1.], [c, s, 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(
        plane,
        &[[c0 - w0, -z0], [c0 + w0, -z0], [c0 + w0, z0], [c0 - w0, z0]],
    )?;
    let stock = revolve(&blank, Axis::Y, sector.to_radians())?;
    let pose = Placement::new([c0, 0., -depth], [1., 0., 0.], [0., 1., 0.])?;
    let tool = revolve(
        &Profile::new(
            pose.in_axes([1., 0., 0.], [0., 0., 1.])?,
            vec![
                Segment::circular_arc([0., 0.], [0., -r], std::f64::consts::FRAC_PI_2)?,
                Segment::line([r, 0.], [r, upper]),
                Segment::line([r, upper], [0., upper]),
                Segment::line([0., upper], [0., -r]),
            ],
        )?,
        Axis::Y,
        2. * std::f64::consts::PI,
    )?;
    let motion = Motion::Screw {
        rise: [pitch, 0.],
        turns: [-start / 360., sweep / 360.],
    };
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

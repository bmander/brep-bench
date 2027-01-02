{
    let [r, h, side, a, b, c, d, y, z, p] = dimensions(
        "screw-spline",
        [50., 200., 80., 35., 45., 80., 120., 15., 10., 60.],
    )?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    let frame = Placement::new([0., side, 0.], [1., 0., 0.], [0., 0., 1.])?;
    let curve =
        Segment::periodic_cubic(&[[a, 0.], [b, -y], [c, -y], [d, -z], [d, z], [c, y], [b, y]])?;
    let tool = extrude(&Profile::new(frame, vec![curve])?, [0., 0., 2. * side])?;
    let path = Motion::Screw {
        rise: [p, 0.],
        turns: [-0.25, 3.75],
    };
    boolean(
        &rod,
        Operand::Swept(&tool, Motion::InStock(&path)),
        Boolean::Cut,
    )
}

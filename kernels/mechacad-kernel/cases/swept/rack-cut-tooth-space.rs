{
    let [r, h, z, t, a, w, b, d, pitch, span] = dimensions(
        "rolling-tooth",
        [22., 6., 2., 10., 18., 6., 0.842856, 3.026666, 20., 60.],
    )?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Motion, Profile, extrude},
    };
    let stock = _input
        .in_axes([1., 0., 0.], [0., 0., -1.])?
        .cylinder(r, h)?;
    let frame = Placement::IDENTITY.at([0., 0., -z])?;
    let rack = Profile::polygon(frame, &[[a, -b], [a + w, -d], [a + w, d], [a, b]])?;
    let tool = extrude(&rack, [0., 0., t])?;
    let limit = span.to_radians();
    let travel = Motion::Roll {
        pitch,
        angles: [-limit, limit],
    };
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&travel)),
        Boolean::Cut,
    )
}

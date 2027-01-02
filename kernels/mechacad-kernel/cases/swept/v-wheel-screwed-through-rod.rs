{
    let [r, height, x, a, b, p, z] = dimensions("screw-vee", [5., 20., 14., 10., 7.5, 30., 4.5])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let rod = _input.cylinder(r, height)?;
    let pose = Placement::new([x, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    let spindle = pose.oriented([0., p, -std::f64::consts::TAU * z], [1., 0., 0.])?;
    let half = (a - b) / 3_f64.sqrt();
    let profile = Profile::polygon(Placement::IDENTITY, &[[a, 0.], [b, half], [b, -half]])?;
    let tool = revolve(&profile, Axis::Y, std::f64::consts::TAU)?.placed(spindle)?;
    let screw = Motion::Screw {
        rise: [p, 0.],
        turns: [-0.4, 16. / 15.],
    };
    boolean(
        &rod,
        Operand::Swept(&tool, Motion::InStock(&screw)),
        Boolean::Cut,
    )
}

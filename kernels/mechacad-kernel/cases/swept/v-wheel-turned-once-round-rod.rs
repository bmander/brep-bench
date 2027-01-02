{
    let [r, height, x, a, b, angle, z] =
        dimensions("turn-vee", [5., 20., 14., 10., 7.5, 20., 10.])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let stock = _input.cylinder(r, height)?;
    let h = (a - b) * 30_f64.to_radians().tan();
    let q = Profile::polygon(Placement::IDENTITY, &[[b, -h], [a, 0.], [b, h]])?;
    let (s, c) = angle.to_radians().sin_cos();
    let pose = Placement::from_plane([x, 0., z], [0., s, c], [1., 0., 0.])?;
    let tool = revolve(&q, Axis::Y, std::f64::consts::TAU)?.placed(pose)?;
    let motion = Motion::TurnInterval([0., std::f64::consts::TAU]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

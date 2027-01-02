{
    let [r, h, x, l, p, b, t, angle] =
        dimensions("screw-slot", [5., 20., 4., 8., 6., 1., 1.5, 3.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let rod = _input.cylinder(r, h)?;
    let frame = Placement::new([x, 0., 0.], [0., 1., 0.], [0., 0., 1.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep_between};
    let section = |r| Profile::rounded_rectangle(frame, [t, 0.], r);
    let tip = b - l * angle.to_radians().tan();
    let tool = sweep_between(&[section(tip)?], &[section(b)?], Path::Line { length: l })?;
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

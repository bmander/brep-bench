{
    let [x, y, z, r, a] = dimensions("drill-point", [20., 10., 4., 2., 59.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([0., -y / 2., 0.], [x, y / 2., z])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let h = z + 2. + r / a.to_radians().tan();
    let p = Placement::new([x / 2., 0., 0.], [1., 0., 0.], [0., 0., 1.])?;
    let section = Profile::polygon(p, &[[0., z + 2.], [r, h], [r, z + 10.], [0., z + 10.]])?;
    let tool = revolve(&section, Axis::Y, std::f64::consts::TAU)?;
    let d = [0., 0., -z - 16.];
    boolean(
        &plate,
        Operand::Swept(&tool, Motion::Translate(d)),
        Boolean::Cut,
    )
}

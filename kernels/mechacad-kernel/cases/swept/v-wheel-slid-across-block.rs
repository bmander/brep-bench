{
    let [x, y, z, r, t, slope] = dimensions("vee-groove", [20., 10., 10., 6., 2., 3_f64.sqrt()])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let block = _input.block_between([0., -y / 2., 0.], [x, y / 2., z])?;
    let half = r / 2. / slope;
    let profile = Profile::polygon(
        Placement::IDENTITY,
        &[[r, 0.], [r / 2., half], [r / 2., -half]],
    )?;
    let frame = Placement::new([-r - 2., 0., z + r - t], [1., 0., 0.], [0., 0., -1.])?;
    let wheel = revolve(&profile, Axis::Y, std::f64::consts::TAU)?.placed(frame)?;
    boolean(
        &block,
        Operand::Swept(&wheel, Motion::Translate([x + 2. * r + 4., 0., 0.])),
        Boolean::Cut,
    )
}

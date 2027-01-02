{
    let [head, neck, a, depth] = dimensions("t-slot-corner", [8., 4., 5., 12.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::{Axis, Motion, Profile, revolve}};
    let plate = _input.block_between([0., 0., -20.], [100., 80., 0.])?;
    // The mill's half section, in distance from its axis and height.
    let mill = |x, y| {
        let half = Placement::IDENTITY.at([x, y, -depth])?.oriented([0., -1., 0.], [1., 0., 0.])?;
        let section = Profile::polygon(half, &[[0., 0.], [head, 0.], [head, a], [neck, a], [neck, 30.], [0., 30.]])?;
        revolve(&section, Axis::Y, std::f64::consts::TAU)
    };
    let along = Motion::Translate([75., 0., 0.]);
    let plate = boolean(&plate, Operand::Swept(&mill(-15., 50.)?, Motion::InStock(&along)), Boolean::Cut)?;
    let back = Motion::Translate([0., -65., 0.]);
    boolean(&plate, Operand::Swept(&mill(60., 50.)?, Motion::InStock(&back)), Boolean::Cut)
}

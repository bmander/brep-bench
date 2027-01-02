{
    let [a, b, t, h, r] = dimensions("turned-round", [20., 12., 60., 100., 4.])?;
    use mechacad_kernel::ops::{Axis, Profile, revolve};
    let f = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;

    let profile = Profile::polygon(
            f,
            &[[0., 0.], [a, 0.], [a, t], [b, t], [b, t + h], [0., t + h]],
        )?;
        let shaft = revolve(&profile, Axis::Y, std::f64::consts::TAU)?;
        let part = crate::solid_in::model(shaft)?;
        part.fillet_edges(
            mechacad_kernel::ops::blend::EdgeSet::on_circle(&part, [b, t]),
            mechacad_kernel::ops::blend::Blend::Round { radius: r },
        )
}

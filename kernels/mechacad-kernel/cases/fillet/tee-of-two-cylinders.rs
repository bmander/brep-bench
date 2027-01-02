{
    let [r, w, b, z, f] = dimensions("roll-cross", [6., 20., 3., 15., 1.])?;
    use mechacad_kernel::ops::blend::{Boss, Host};
    let part = crate::solid_in::model(
        _input.join_boss(
            Host::Cylinder {
                radius: r,
                limits: [-w, w],
            },
            Boss {
                x: [0., 0.],
                y: 0.,
                radius: b,
                top: z,
            },
        )?,
    )?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::wall_crossings(&part),
        mechacad_kernel::ops::blend::Blend::Round { radius: f },
    )
}

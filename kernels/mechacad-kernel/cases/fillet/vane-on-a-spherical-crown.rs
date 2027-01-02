{
    let [r, a, h, x, len, b, z, f] =
        dimensions("roll-vane", [800., 100., 3., 22., 66., 2., 31., 2.])?;
    use mechacad_kernel::ops::blend::{Boss, Host};
    let part = crate::solid_in::model(
        _input.join_boss(
            Host::Crown {
                radius: r,
                rim: a,
                height: h,
            },
            Boss {
                x: [x, x + len],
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

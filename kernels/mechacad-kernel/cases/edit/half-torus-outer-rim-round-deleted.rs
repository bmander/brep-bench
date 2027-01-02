{
    let [c, r, t] = dimensions("restore-ring", [6., 2., 0.5])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Flank::{Circular, Line},
    };
    let stock = _input.blend_revolution(
        &[
            Line([c - r, 0.]),
            Circular {
                start: [c + r, 0.],
                center: [c, 0.],
                radius: r,
                ccw: true,
            },
            Circular {
                start: [c, r],
                center: [c, 0.],
                radius: r,
                ccw: true,
            },
        ],
        &[(1, Blend::Round { radius: t })],
    )?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |a, _, line| !line && a[1] == 0. && a[0] > c)
    })
}

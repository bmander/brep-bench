{
    let [r, t] = dimensions("restore-hemisphere", [5., 1.])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Flank::{Circular, Line},
    };
    let stock = _input.blend_revolution(
        &[
            Line([0., 0.]),
            Circular {
                start: [r, 0.],
                center: [0., 0.],
                radius: r,
                ccw: true,
            },
            Line([0., r]),
        ],
        &[(1, Blend::Round { radius: t })],
    )?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |a, _, line| !line && a[1] == 0.)
    })
}

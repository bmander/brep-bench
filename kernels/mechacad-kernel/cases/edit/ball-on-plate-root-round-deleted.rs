{
    let [r, x, y, f] = dimensions("restore-crown", [3., 8., 2., 1.])?;
    use mechacad_kernel::ops::blend::Flank::{Circular, Line};
    let stock = _input.blend_revolution(
        &[
            Line([0., -y]),
            Line([x, -y]),
            Line([x, 0.]),
            Circular {
                start: [r + f, 0.],
                center: [r + f, f],
                radius: f,
                ccw: false,
            },
            Circular {
                start: [r, f],
                center: [0., f],
                radius: r,
                ccw: true,
            },
            Line([0., r + f]),
        ],
        &[],
    )?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |a, b, line| !line && a[1] == 0. && b[1] == f)
    })
}

{
    let [r, h, q, f] = dimensions("restore-dome", [4., 6., 5., 1.])?;
    let z = h - ((q - r) * (q + r)).sqrt();
    use mechacad_kernel::ops::blend::{
        Blend,
        Flank::{Circular, Line},
    };
    let stock = _input.blend_revolution(
        &[
            Line([0., 0.]),
            Line([r, 0.]),
            Circular {
                start: [r, h],
                center: [0., z],
                radius: q,
                ccw: true,
            },
            Line([0., z + q]),
        ],
        &[(2, Blend::Round { radius: f })],
    )?;
    let stock = stock.split_turn(1.5)?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::on_section(part, |_, b, line| !line && b[0] > 0.)
    })
}

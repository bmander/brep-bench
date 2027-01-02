{
    let [x, y, h, r, t] = dimensions("restore-hole", [20., 10., 10., 2., 2.])?;
    use mechacad_kernel::ops::Opening;
    use mechacad_kernel::ops::blend::{Region, Run};
    let rim = Run::circle([x / 2., y / 2.], r)?;
    let stock = crate::solid_in::blend_ends(_input.extrude_chain(
        &rim,
        [0., h],
        Region::Through {
            low: [0., 0.],
            high: [x, y],
        },
         )?, &[Opening::Top],mechacad_kernel::ops::blend::Blend::Distances{before:t,after:t})?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::end_transitions(part, &[Opening::Top])
    })
}

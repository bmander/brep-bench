{
    let [x, y, h, z, r, f] = dimensions("pocket-restored", [10., 10., 10., 4., 4., 1.])?;
    use mechacad_kernel::ops::Opening;
    use mechacad_kernel::ops::blend::{Region, Run};
    let rim = Run::circle([0., 0.], r)?;
    let stock = crate::solid_in::blend_ends(_input.extrude_chain(
        &rim,
        [z, h],
        Region::Pocket {
            low: [-x, -y],
            high: [x, y],
            floor: 0.,
        },
         )?, &[Opening::Bottom],mechacad_kernel::ops::blend::Blend::Distances{before:f,after:f})?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::end_transitions(part, &[Opening::Bottom])
    })
}

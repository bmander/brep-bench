{
    let [x, y, h, r, t] = dimensions("unround-top", [20., 12., 8., 3., 1.])?;
    use mechacad_kernel::ops::Opening;
    use mechacad_kernel::ops::blend::{Region, Run};
    let rim = Run::rounded(&[([0., 0.], r), ([x, 0.], r), ([x, y], r), ([0., y], r)])?;
    let stock = crate::solid_in::rim(_input,&rim, [0., h], Region::Prism, [0., t])?;
    crate::solid_in::delete_faces(stock, |part| {
        mechacad_kernel::FaceSet::end_transitions(part, &[Opening::Top])
    })
}

{
    use crate::solid_in::Parallel as _;
    let [x, y, h, r, d] = dimensions("bored-through", [20., 20., 4., 3., 4.])?;
    mechacad_kernel::ops::BoredStock {
        frame: _input,
        size: [x, y, h],
        fillet: 0.,
        radius: r,
        depth: None,
    }
    .parallel(d, mechacad_kernel::ops::Join::Round)
}

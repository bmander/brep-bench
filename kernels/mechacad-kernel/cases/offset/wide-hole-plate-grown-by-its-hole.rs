{
    use crate::solid_in::Parallel as _;
    let [x, y, h, r, d] = dimensions("bored-through", [60., 60., 4., 20., 20.])?;
    mechacad_kernel::ops::BoredStock {
        frame: _input,
        size: [x, y, h],
        fillet: 0.,
        radius: r,
        depth: None,
    }
    .parallel(d, mechacad_kernel::ops::Join::Round)
}

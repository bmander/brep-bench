{
    use crate::solid_in::Parallel as _;
    let [x, y, h, r, z, d] = dimensions("bored-blind", [20., 20., 10., 3., 8., 4.])?;
    mechacad_kernel::ops::BoredStock {
        frame: _input,
        size: [x, y, h],
        fillet: 0.,
        radius: r,
        depth: Some(z),
    }
    .parallel(d, mechacad_kernel::ops::Join::Round)
}

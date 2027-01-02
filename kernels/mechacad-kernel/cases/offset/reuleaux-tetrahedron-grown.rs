{
    let [s, d] = dimensions("reuleaux-grown", [10., 1.])?;
    use crate::solid_in::Parallel as _;
    crate::stock::reuleaux(_input, s)?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

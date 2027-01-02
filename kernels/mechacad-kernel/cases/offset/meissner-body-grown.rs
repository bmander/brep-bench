{
    let [s, d] = dimensions("meissner-grown", [10., 1.])?;
    use crate::solid_in::Parallel as _;
    crate::stock::meissner(_input, s, [[0, 1], [0, 2], [0, 3]])?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

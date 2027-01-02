{
    let [s, d] = [10., 1.];
    use crate::solid_in::Parallel as _;
    crate::reuleaux::meissner(_input, s, [[0, 1], [0, 2], [0, 3]])?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

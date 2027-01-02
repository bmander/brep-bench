{
    let [s, d] = [10., 1.];
    use crate::solid_in::Parallel as _;
    crate::reuleaux::reuleaux(_input, s)?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

{
    use crate::solid_in::Parallel as _;
    let [c, r, d] = [10., 3., -1.5];
    _input
        .torus(c, r)?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

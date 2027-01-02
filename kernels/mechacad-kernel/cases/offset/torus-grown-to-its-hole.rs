{
    use crate::solid_in::Parallel as _;
    let [c, r, d] = dimensions("parallel-ring", [4., 2., 2.])?;
    _input
        .torus(c, r)?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

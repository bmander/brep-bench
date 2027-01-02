{
    use crate::solid_in::Parallel as _;
    let [a, b, d] = dimensions("parallel-spheroid", [6., 3., 1.])?;
    _input
        .ellipsoid([a, a, b])?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

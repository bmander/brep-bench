{
    use crate::solid_in::Parallel as _;
    let [x, a, b, d] = dimensions("cavity", [10., 6., 3., -1.])?;
    let outer = _input.block_between([-x; 3], [x; 3])?;
    let void = _input.ellipsoid([a, a, b])?;
    outer
        .enclose(&void)?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

{
    use crate::solid_in::Parallel as _;
    let [r, h, t] = dimensions("parallel-cone", [3., 4., 1.])?;
    _input
        .frustum(r, 0., h)?
        .parallel(t, mechacad_kernel::ops::Join::Round)
}

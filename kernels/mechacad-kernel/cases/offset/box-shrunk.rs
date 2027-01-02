{
    use crate::solid_in::Parallel as _;
    let [x, y, h, t] = [10., 8., 6., -1.];
    _input
        .block(x, y, h)?
        .parallel(t, mechacad_kernel::ops::Join::Round)
}

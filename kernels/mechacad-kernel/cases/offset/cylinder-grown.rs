{
    use crate::solid_in::Parallel as _;
    let [r, h, t] = [5., 10., 1.];
    _input
        .cylinder(r, h)?
        .parallel(t, mechacad_kernel::ops::Join::Round)
}

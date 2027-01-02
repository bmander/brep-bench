{
    use crate::solid_in::Parallel as _;
    let [r, t] = dimensions("parallel-ball", [5., 2.])?;
    _input
        .revolve_ellipse(r, r)?
        .parallel(t, mechacad_kernel::ops::Join::Round)
}

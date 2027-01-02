{
    use crate::solid_in::Parallel as _;
    let [r, z, t] = dimensions("barrel", [5., 3., 1.])?;
    _input
        .spherical_slice(r, [-z, z])?
        .parallel(-t, mechacad_kernel::ops::Join::Round)
}

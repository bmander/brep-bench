{
    let [half, d] = dimensions("sunk-shrunk", [20., 1.])?;
    use crate::solid_in::Parallel as _;
    crate::stock::countersunk(_input, half)?
        .parallel(-d, mechacad_kernel::ops::Join::Round)
}

{
    let [p, q, h, lean, d] = dimensions("taper-shrunk", [12., 8., 20., 15., 4.])?;
    use crate::solid_in::Parallel as _;
    crate::stock::tapered(_input, [p, q], h, lean)?
        .parallel(-d, mechacad_kernel::ops::Join::Sharp)
}

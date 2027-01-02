{
    let [p, q, h, lean, d] = dimensions("taper-shrunk", [20., 15., 20., 3., 0.5])?;
    use crate::solid_in::Parallel as _;
    crate::stock::tapered(_input, [p, q], h, lean)?
        .parallel(-d, mechacad_kernel::ops::Join::Sharp)
}

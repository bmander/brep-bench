{
    let [x, y, z, d] = [30., 20., 12., 3.];
    use crate::solid_in::Parallel as _;
    crate::stock::cut_corner(_input, [x, y, z], [12., 8., 4.])?
        .parallel(-d, mechacad_kernel::ops::Join::Sharp)
}

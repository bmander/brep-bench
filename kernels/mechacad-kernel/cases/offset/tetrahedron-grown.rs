{
    use crate::solid_in::Parallel as _;
    let [a, d] = dimensions("tetra-out", [3., 1.])?;
    _input
        .convex_polyhedron(
            &[[a, a, a], [a, -a, -a], [-a, a, -a], [-a, -a, a]],
            &[&[0, 1, 2], &[0, 3, 1], &[0, 2, 3], &[1, 3, 2]],
        )?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

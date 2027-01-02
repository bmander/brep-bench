{
    use crate::solid_in::Parallel as _;
    let [a, b, c, d] = parameters("disphenoid", [
        ("half_length", 3.), ("half_width", 3.), ("half_height", 3.), ("growth", 1.),
    ])?;
    _input
        .convex_polyhedron(
            &[[a, b, c], [a, -b, -c], [-a, b, -c], [-a, -b, c]],
            &[&[0, 1, 2], &[0, 3, 1], &[0, 2, 3], &[1, 3, 2]],
        )?
        .parallel(d, mechacad_kernel::ops::Join::Round)
}

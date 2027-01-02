{
    let [x, w, y, z, p, n] = dimensions("screw-tetra", [3., 2., 1., 1., 5., 1.5])?;
    use mechacad_kernel::ops::Motion;
    let cell = _input.convex_polyhedron(
        &[[x + w, y, z], [x + w, -y, -z], [x, y, -z], [x, -y, z]],
        &[&[0, 1, 2], &[0, 3, 1], &[0, 2, 3], &[1, 3, 2]],
    )?;
    cell.swept(Motion::Screw {
        rise: [p, 0.],
        turns: [0., n],
    })
}

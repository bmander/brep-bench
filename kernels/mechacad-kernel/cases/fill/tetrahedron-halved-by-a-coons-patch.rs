{
    let [s] = dimensions("coons-halves", [10.])?;
    use mechacad_kernel::{Facing, Solid, nurbs::Net};
    let at = |p: [f64; 3]| _input.point(p).map(|[x, y, z]| [x, y, z, 1.]);
    let [a, b] = [at([s, s, s])?, at([s, -s, -s])?];
    let [c, d] = [at([-s, s, -s])?, at([-s, -s, s])?];
    // The Coons patch of four straight edges is bilinear.
    let patch = Net { degrees: [1, 1], columns: 2, knots: None, poles: vec![d, c, b, a] };
    let flat = [[a, b, c], [b, d, c]]
        .map(|p| vec![(0..3).map(|i| vec![p[i], p[(i + 1) % 3]]).collect::<Vec<_>>()]);
    let faces = [Facing::Patch(&patch), Facing::Flat(&flat[0]), Facing::Flat(&flat[1])];
    Solid::try_from(&faces[..])
}

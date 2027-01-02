{
    use mechacad_kernel::{Facing, Solid, nurbs::Net};
    let at = |p: [f64; 3]| _input.point(p).map(|[x, y, z]| [x, y, z, 1.]);
    let row = |ps: &[[f64; 3]]| ps.iter().map(|&p| at(p)).collect::<Result<Vec<_>, _>>();
    let bowed = |s: f64| row(&[[-3., 2. * s, 3.], [-1., 2.6 * s, 3.], [1., 2.6 * s, 3.], [3., 2. * s, 3.]]);
    // The straight edge below with the same degree, so that a ruling keeps x.
    let straight = |s: f64| row(&[[-3., 2. * s, 0.], [-1., 2. * s, 0.], [1., 2. * s, 0.], [3., 2. * s, 0.]]);
    let side = |s: f64| {
        let poles = [straight(s)?, bowed(s)?].concat();
        Ok::<_, mechacad_kernel::Refusal>(Net { degrees: [1, 3], columns: 4, knots: None, poles })
    };
    let [front, back] = [side(-1.)?, side(1.)?];
    let corner = |x: f64, y: f64, z: f64| [3. * x, 2. * y, 3. * z];
    let line = |a: [f64; 3], b: [f64; 3]| row(&[a, b]);
    let end = |x: f64| {
        let c = [corner(x, -1., 0.), corner(x, 1., 0.), corner(x, 1., 1.), corner(x, -1., 1.)];
        (0..4).map(|i| line(c[i], c[(i + 1) % 4])).collect::<Result<Vec<_>, _>>()
    };
    let mut over = bowed(1.)?;
    over.reverse();
    let top = vec![bowed(-1.)?, line(corner(1., -1., 1.), corner(1., 1., 1.))?, over, line(corner(-1., 1., 1.), corner(-1., -1., 1.))?];
    let mut under = straight(1.)?;
    under.reverse();
    let bottom = vec![straight(-1.)?, line(corner(1., -1., 0.), corner(1., 1., 0.))?, under, line(corner(-1., 1., 0.), corner(-1., -1., 0.))?];
    let flat = [vec![top], vec![bottom], vec![end(-1.)?], vec![end(1.)?]];
    let faces: Vec<_> = [Facing::Patch(&front), Facing::Patch(&back)]
        .into_iter()
        .chain(flat.iter().map(|f| Facing::Flat(f)))
        .collect();
    Solid::try_from(&faces[..])
}

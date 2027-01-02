{
    use mechacad_kernel::{Facing, Solid, nurbs::Net};
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, TAU};
    let [gap] = parameters("staggered-elbow", [("gap", 0.001)])?;
    let phi = TAU - gap;
    // Arcs of up to a quarter turn as poles of cosine, sine and weight.
    let arcs = |from: f64, to: f64, n: usize| -> Vec<[f64; 3]> {
        let half = (to - from) / (2 * n) as f64;
        (0..=2 * n)
            .map(|k| {
                let (s, c) = (from + half * k as f64).sin_cos();
                let w = if k % 2 == 0 { 1. } else { half.cos() };
                [c / w, s / w, w]
            })
            .collect()
    };
    let place = |[c, s, w]: [f64; 3], [r, z, v]: [f64; 3]| {
        _input.point([r * c, r * s, z]).map(|[x, y, z]| [x, y, z, w * v])
    };
    let tube = |q: f64, from: f64| -> Vec<[f64; 3]> {
        arcs(from, from + FRAC_PI_2, 1).into_iter().map(|[c, s, w]| [20. + q * c, q * s, w]).collect()
    };
    let mut sheets = vec![];
    let mut ends = vec![];
    for q in [4., 3.] {
        for (from, to, first) in [(0., phi / 2., 0.), (phi / 2., phi, FRAC_PI_4)] {
            for j in 0..4 {
                let across = tube(q, first + j as f64 * FRAC_PI_2);
                let mut poles = vec![];
                for u in arcs(from, to, 2) {
                    for &v in &across {
                        poles.push(place(u, v)?)
                    }
                }
                sheets.push(Net { degrees: [2, 2], columns: 3, knots: None, poles })
            }
        }
    }
    for u in [0., phi] {
        let (s, c) = f64::sin_cos(u);
        let ring = |q: f64| {
            (0..4)
                .map(|j| {
                    let arc = tube(q, FRAC_PI_8 + j as f64 * FRAC_PI_2);
                    arc.into_iter().map(|v| place([c, s, 1.], v)).collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()
        };
        ends.push(vec![ring(4.)?, ring(3.)?])
    }
    let faces: Vec<Facing<'_>> = (sheets.iter().map(Facing::Patch))
        .chain(ends.iter().map(|r| Facing::Flat(r)))
        .collect();
    Solid::try_from(&faces[..])
}

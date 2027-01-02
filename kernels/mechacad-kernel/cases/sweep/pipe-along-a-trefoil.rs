{
    let [q] = dimensions("trefoil-pipe", [1.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    // Products of polynomials by their Bernstein controls.
    fn times(a: &[f64], b: &[f64]) -> Vec<f64> {
        let choose = |n: usize, k: usize| (0..k).fold(1., |c, i| c * (n - i) as f64 / (i + 1) as f64);
        let (m, n) = (a.len() - 1, b.len() - 1);
        let mut out = vec![0.; m + n + 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] += x * y * choose(m, i) * choose(n, j) / choose(m + n, i + j)
            }
        }
        out
    }
    fn sum(a: &[f64], p: f64, b: &[f64], q: f64) -> Vec<f64> {
        a.iter().zip(b).map(|(x, y)| x * p + y * q).collect()
    }
    // The curve starts at (8, 0, 6) towards (36, 40, 27).
    let turned = |p: mechacad_kernel::Placement| p.oriented([36., 40., 27.], [0., 0., 1.]);
    let own = turned(mechacad_kernel::Placement::IDENTITY)?;
    let axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|a| own.vector(a));
    const PARTS: usize = 8;
    let half = std::f64::consts::PI / PARTS as f64;
    let mut poles: Vec<[f64; 4]> = vec![];
    for part in 0..PARTS {
        // Cosine and sine over an arc as conics with one weight, then those
        // of twice and three times the angle, all over its third power.
        let at = |k: usize| ((2 * part + k) as f64 * half).sin_cos();
        let (c, s) = ([0, 1, 2].map(|k| at(k).1), [0, 1, 2].map(|k| at(k).0));
        let w = [1., half.cos(), 1.];
        let c2 = sum(&times(&c, &c), 1., &times(&s, &s), -1.);
        let s2 = times(&c, &s).iter().map(|x| 2. * x).collect::<Vec<_>>();
        let c3 = sum(&times(&c2, &c), 1., &times(&s2, &s), -1.);
        let s3 = sum(&times(&s2, &c), 1., &times(&c2, &s), 1.);
        let w3 = times(&times(&w, &w), &w);
        let below = sum(&w3, 5., &s3, -3.);
        let (c2, s2) = (times(&c2, &w), times(&s2, &w));
        for i in usize::from(part > 0)..=6 {
            let at = [40. * c2[i], 40. * s2[i], 30. * c3[i]].map(|x| x / below[i]);
            let d = [at[0] - 8., at[1], at[2] - 6.];
            let [x, y, z] = axes.map(|a| a[0] * d[0] + a[1] * d[1] + a[2] * d[2]);
            poles.push([x, y, z, below[i]])
        }
    }
    let last = poles.len() - 1;
    for k in [0, last] {
        poles[k] = [0., 0., 0., poles[k][3]]
    }
    let mut knots = vec![0.; 7];
    for k in 1..PARTS {
        knots.extend([k as f64; 6])
    }
    knots.extend([PARTS as f64; 7]);
    let disk = Profile::disk(turned(_input.at([8., 0., 6.])?)?, q)?;
    sweep(&disk, &[], Path::Rational { degree: 6, knots: &knots, poles: &poles, twist: 0. })
}

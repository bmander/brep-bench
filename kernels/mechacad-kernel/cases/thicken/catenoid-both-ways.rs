{
    let [a, d] = dimensions("catenoid-wall", [4., 0.5])?;
    use mechacad_kernel::ops::{Join, Segment, Sheet};
    // (a cosh u, a u) by its Taylor polynomials, eight along the way. What
    // they leave out is less than 1e-15.
    const N: usize = 9;
    const PARTS: usize = 8;
    let place = |k: usize| k as f64 * 2. / PARTS as f64 - 1.;
    let choose = |n: usize, k: usize| (0..k).fold(1., |c, i| c * (n - i) as f64 / (i + 1) as f64);
    let mut poles: Vec<[f64; 3]> = vec![];
    for part in 0..PARTS {
        let [u, v] = [place(part), place(part + 1)];
        let (middle, half) = ((u + v) / 2., (v - u) / 2.);
        // Powers of s in -1..1, then those of t = (s + 1)/2.
        let mut term = 1.;
        let mut powers = [0.; N + 1];
        for n in 0..=N {
            let c = term * if n % 2 == 0 { middle.cosh() } else { middle.sinh() };
            for (k, power) in powers.iter_mut().enumerate().take(n + 1) {
                let sign = if (n - k) % 2 == 0 { 1. } else { -1. };
                *power += c * choose(n, k) * 2f64.powi(k as i32) * sign
            }
            term *= half / (n + 1) as f64
        }
        for i in 0..=N {
            if i == 0 && part > 0 {
                continue;
            }
            let x = (0..=i).map(|k| choose(i, k) / choose(N, k) * powers[k]).sum::<f64>();
            let x = match i {
                0 => u.cosh(),
                N => v.cosh(),
                _ => x,
            };
            poles.push([a * x, a * (u + (v - u) * i as f64 / N as f64), 1.])
        }
    }
    let meridian = [Segment::spline(N, poles)];
    let sheet = Sheet::Turned { frame: _input, meridian: &meridian, angle: std::f64::consts::TAU };
    crate::solid_in::thicken(sheet, [-d, d], Join::Round)
}

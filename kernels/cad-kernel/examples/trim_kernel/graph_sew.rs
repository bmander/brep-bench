//! Bernstein enclosure of H(u(t),v(t))-z(t) on complete trim spans.
//! Each stage is the de Casteljau blend from GraphSew.lean, with
//! polynomial weights whose products use the Bernstein product rule.
fn choose(n: usize, k: usize) -> f64 {
    (1..=k.min(n - k)).fold(1., |a, i| a * (n + 1 - i) as f64 / i as f64)
}

fn bound(d: usize, h: &[f64], c: usize, edges: &[[f64; 3]]) -> f64 {
    let width = (2 * d + 1) * c + 1;
    let mut net = vec![0.; width * h.len()];
    let weights: Vec<Vec<f64>> = (1..=2 * d)
        .map(|l| {
            let n = l * c;
            (0..=n)
                .flat_map(|i| {
                    (0..=c).map(move |j| choose(n, i) * choose(c, j) / choose(n + c, i + j))
                })
                .collect()
        })
        .collect();
    let mut tmp = vec![0.; width];
    let mut worst: f64 = 0.;
    for span in edges.chunks_exact(c + 1) {
        for (a, &z) in net.chunks_exact_mut(width).zip(h) {
            for (x, t) in a.iter_mut().zip(span) {
                *x = z - t[2];
            }
        }
        for (stage, w) in weights.iter().enumerate() {
            let n = (stage + 1) * c;
            let axis = usize::from(stage < d);
            let (rows, cols, step) = if axis == 1 {
                (d + 1, d - stage, 1)
            } else {
                (2 * d - stage, 1, d + 1)
            };
            for row in 0..rows {
                for col in 0..cols {
                    let pos = (row * (d + 1) + col) * width;
                    let other = pos + step * width;
                    tmp[..=n + c].fill(0.);
                    for (i, coef) in w.chunks_exact(c + 1).enumerate() {
                        let a = net[pos + i];
                        let b = net[other + i];
                        for (j, x) in span.iter().enumerate() {
                            tmp[i + j] += coef[j] * (a + x[axis] * (b - a));
                        }
                    }
                    net[pos..=pos + n + c].copy_from_slice(&tmp[..=n + c]);
                }
            }
        }
        for z in &net[..width] {
            if !z.is_finite() {
                return f64::INFINITY;
            }
            worst = worst.max(z.abs());
        }
    }
    worst
}

// Caller provides (d+1)^2 heights and m*(c+1) normalized (u,v,z)
// coefficients. Inputs use increasing indices, v varying fastest.
#[no_mangle]
unsafe extern "C" fn trim_graph_bound(
    d: usize,
    h: *const f64,
    c: usize,
    m: usize,
    edges: *const [f64; 3],
) -> f64 {
    if !(1..=10).contains(&d)
        || !(1..=16).contains(&c)
        || !(1..=1_000_000).contains(&m)
        || h.is_null()
        || edges.is_null()
    {
        return f64::INFINITY;
    }
    unsafe {
        bound(
            d,
            std::slice::from_raw_parts(h, (d + 1) * (d + 1)),
            c,
            std::slice::from_raw_parts(edges, m * (c + 1)),
        )
    }
}

#[test]
fn interior_discrepancy_despite_matching_endpoints() {
    let h = [0., 0., 0., 1.];
    let e = [[0., 1., 0.], [1., 0., 0.]];
    let r = bound(1, &h, 1, &e);
    assert!((0.25..=0.5).contains(&r));
    let exact = [[0., 1., 0.], [0.5, 0.5, 0.5], [1., 0., 0.]];
    assert!(bound(1, &h, 2, &exact) < 1.0e-14);
}

#[test]
fn asymmetric_quadratic_across_spans() {
    // H = u² + 2v. First follow u=t, v=1-t, then u=1-t, v=0.
    let h = [0., 1., 2., 0., 1., 2., 1., 2., 3.];
    let mut e = [
        [0., 1., 2.],
        [0.5, 0.5, 1.],
        [1., 0., 1.],
        [1., 0., 1.],
        [0.5, 0., 0.],
        [0., 0., 0.],
    ];
    assert!(bound(2, &h, 2, &e) < 1.0e-14);
    e[5][2] = -0.002;
    assert!((bound(2, &h, 2, &e) - 0.002).abs() < 1.0e-14);
    e[1][2] = f64::NAN;
    assert!(bound(2, &h, 2, &e).is_infinite());
}

//! Locate transverse intersections between regular runs on the two
//! sides of a reversed run. These are seeds, never new vertices.
type Row = [f64; 3]; // x,y on A and relative orientation on B

fn seed(p: Row, a: Row, q: Row, b: Row) -> Option<[f64; 2]> {
    let sub = |s: Row, t: Row| [s[0] - t[0], s[1] - t[1]];
    let cross = |s: [f64; 2], t: [f64; 2]| s[0] * t[1] - s[1] * t[0];
    let (v, w, d) = (sub(a, p), sub(b, q), sub(q, p));
    let det = cross(v, w);
    // BranchSurgery.crossSeed, excluding coincident and endpoint hits.
    let r = cross(d, w) / det;
    let s = cross(d, v) / det;
    (0. < r && r < 1. && 0. < s && s < 1.).then_some([r, s])
}

fn locate(x: &[Row], out: &mut [[f64; 4]]) -> Option<usize> {
    if x.len() < 5
        || x.iter().flatten().any(|v| !v.is_finite())
        || x.first()?[2] <= 0.
        || x.last()?[2] <= 0.
        || x.iter().any(|p| p[2] == 0.)
    {
        return None;
    }
    let turns: Vec<_> = x
        .windows(2)
        .enumerate()
        .filter_map(|(i, p)| ((p[0][2] > 0.) != (p[1][2] > 0.)).then_some(i))
        .collect();
    let mut lo = 0;
    let mut count = 0;
    let mut last = 0.;
    for (k, pair) in turns.chunks_exact(2).enumerate() {
        let hi = turns.get(2 * k + 2).copied().unwrap_or(x.len() - 1);
        let mut hit = None;
        for i in lo..pair[0] {
            for j in pair[1] + 1..hi {
                if let Some([r, s]) = seed(x[i], x[i + 1], x[j], x[j + 1]) {
                    if hit.is_some() || i as f64 + r <= last {
                        return None;
                    }
                    hit = Some([i as f64, r, j as f64, s]);
                }
            }
        }
        let h = hit?;
        last = h[2] + h[3];
        *out.get_mut(count)? = h;
        count += 1;
        lo = pair[1] + 1;
    }
    Some(count)
}

/// # Safety
/// Supply n aligned input triples and n disjoint writable output
/// quadruples. A zero return also covers ambiguous or singular data.
#[no_mangle]
pub unsafe extern "C" fn trim_fold_seeds(n: usize, x: *const Row, out: *mut [f64; 4]) -> usize {
    if n == 0 {
        return 0;
    }
    let x = unsafe { std::slice::from_raw_parts(x, n) };
    let out = unsafe { std::slice::from_raw_parts_mut(out, n) };
    locate(x, out).unwrap_or_default()
}

#[test]
fn folds_require_a_proper_ordered_crossing() {
    let mut x = [
        [0., 0., 1.],
        [1., 1., 1.],
        [1.5, 0.5, -1.],
        [1., 0., 1.],
        [0., 1., 1.],
    ];
    let mut out = [[0.; 4]; 5];
    assert_eq!(locate(&x, &mut out), Some(1));
    assert_eq!(out[0], [0., 0.5, 3., 0.5]);
    x[2][2] = 1.;
    assert_eq!(locate(&x, &mut out), Some(0));
    x[2][2] = -1.;
    x[4][1] = 0.;
    assert_eq!(locate(&x, &mut out), None);
    x[4][1] = f64::NAN;
    assert_eq!(locate(&x, &mut out), None);
}

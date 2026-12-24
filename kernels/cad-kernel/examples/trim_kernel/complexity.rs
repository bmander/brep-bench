//! Finite-difference obstructions for one fixed, nonrational tensor chart.
//! See ContactComplexity.lean. Unavailable samples are represented by NaN.
fn witnesses(
    rows: &[[f64; 3]],
    width: usize,
    degree: usize,
    tol: f64,
    out: &mut [[usize; 3]],
) -> usize {
    let order = degree + 1;
    let mut weight = [0.; 14];
    weight[0] = 1. / (1usize << order) as f64;
    for i in 1..=order {
        weight[i] = -weight[i - 1] * (order + 1 - i) as f64 / i as f64;
    }
    // Earliest finishing witness first. A knot on an endpoint alone
    // cannot explain the residual for a continuous spline.
    let mut start = 0;
    let mut n = 0;
    'end: for end in order..width {
        let mut step = 1;
        while step * order <= end - start {
            let left = end - step * order;
            for (i, row) in rows.chunks_exact(width).enumerate() {
                if !row[left][0].is_finite() || !row[end][0].is_finite() {
                    continue;
                }
                let mut residual = [0.; 3];
                for (j, w) in weight[..=order].iter().enumerate() {
                    for k in 0..3 {
                        residual[k] += w * row[left + j * step][k];
                    }
                }
                if residual.iter().all(|r| r.is_finite()) && residual.iter().any(|r| r.abs() > tol)
                {
                    out[n] = [left, end, i];
                    n += 1;
                    start = end;
                    continue 'end;
                }
            }
            step *= 2;
        }
    }
    n
}

// Caller supplies m disjoint rows of width n and n output triples.
#[no_mangle]
unsafe extern "C" fn trim_witnesses(
    m: usize,
    n: usize,
    degree: usize,
    tol: f64,
    data: *const [f64; 3],
    out: *mut [usize; 3],
) -> usize {
    if data.is_null()
        || out.is_null()
        || !(1..=12).contains(&degree)
        || !tol.is_finite()
        || tol <= 0.
        || !(1..=8192).contains(&n)
        || !(1..=8192).contains(&m)
    {
        return 0;
    }
    unsafe {
        witnesses(
            std::slice::from_raw_parts(data, m * n),
            n,
            degree,
            tol,
            std::slice::from_raw_parts_mut(out, n),
        )
    }
}

#[test]
fn smooth_and_creased_sections() {
    let mut samples: Vec<_> = (0..33).map(|j| [0., (j * j) as f64, 0.]).collect();
    let mut out = [[0; 3]; 33];
    assert_eq!(witnesses(&samples, 33, 2, 0.001, &mut out), 0);
    samples[15][0] = 0.1;
    assert!(witnesses(&samples, 33, 2, 0.001, &mut out) > 0);
    samples[15][0] = f64::NAN;
    assert_eq!(witnesses(&samples, 33, 2, 0.001, &mut out), 0);
}

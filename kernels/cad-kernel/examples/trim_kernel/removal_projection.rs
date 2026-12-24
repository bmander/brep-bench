//! Single knot deletion in a weighted least-squares fit. The correction
//! has rank one across all coordinates. See RemovalProjection.lean.
//! These scores guide refits. They do not replace the continuous tests.
fn scores(
    samples: usize,
    columns: usize,
    residual: &[f64],
    responses: &[f64],
    amplitudes: &[f64],
    out: &mut [f64],
) -> bool {
    if !residual
        .iter()
        .chain(responses)
        .chain(amplitudes)
        .all(|x| x.is_finite())
    {
        return false;
    }
    let norm = |v: &[f64]| v.iter().fold(0.0_f64, |s, x| s.max(x.abs()));
    let old: Vec<_> = residual.chunks_exact(columns).map(norm).collect();
    for ((score, d), a) in out
        .iter_mut()
        .zip(responses.chunks_exact(samples))
        .zip(amplitudes.chunks_exact(columns))
    {
        let peak = norm(a);
        let mut worst = 0.0_f64;
        for (i, &delta) in d.iter().enumerate() {
            // Triangle bound skips rows that cannot raise the maximum.
            if old[i] + delta.abs() * peak <= worst {
                continue;
            }
            let row = &residual[i * columns..(i + 1) * columns];
            for (&r, &c) in row.iter().zip(a) {
                worst = worst.max((r - delta * c).abs());
            }
        }
        if !worst.is_finite() {
            return false;
        }
        *score = worst;
    }
    true
}

/// # Safety
/// The caller supplies non-overlapping aligned f64 buffers in row-major
/// order, shaped [m,n], [count,m], [count,n] and writable [count].
#[no_mangle]
pub unsafe extern "C" fn trim_removal_scores(
    m: usize,
    n: usize,
    count: usize,
    residual: *const f64,
    responses: *const f64,
    amplitudes: *const f64,
    out: *mut f64,
) -> bool {
    if m == 0
        || n == 0
        || count == 0
        || residual.is_null()
        || responses.is_null()
        || amplitudes.is_null()
        || out.is_null()
        || m > 100_000_000 / n
        || count > 100_000_000 / m.max(n)
    {
        return false;
    }
    unsafe {
        scores(
            m,
            n,
            std::slice::from_raw_parts(residual, m * n),
            std::slice::from_raw_parts(responses, count * m),
            std::slice::from_raw_parts(amplitudes, count * n),
            std::slice::from_raw_parts_mut(out, count),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_corrections() {
        let mut out = [0.; 2];
        assert!(scores(
            2,
            2,
            &[2., 0., 0., 1.],
            &[1., 0., 0., -2.],
            &[2., 0., 1., 2.],
            &mut out
        ));
        assert_eq!(out, [1., 5.]);
        assert!(!scores(1, 1, &[f64::NAN], &[2.], &[1.], &mut out[..1]));
    }
}

//! Refitting and full-span auditing in a common Bernstein basis.
//! See SeamReduction.lean. Least squares proposes, the coefficient
//! enclosure decides. Both curves have exactly the same parameter.
use super::trimmed::extract;
use std::slice;

type Point = [f64; 3];
const MAX: usize = 16;
fn valid(t: &[f64], p: usize) -> bool {
    t.len() >= 2 * (p + 1)
        && t.iter().all(|x| x.is_finite())
        && t.windows(2).all(|w| w[0] <= w[1])
        && t[0] < t[t.len() - 1]
        && t[p] == t[0]
        && t[t.len() - 1 - p] == t[t.len() - 1]
        && t.windows(p + 2).all(|w| w[0] != w[p + 1])
}

// Restrict a scalar Bernstein residual to equal half spans.
// The endpoints of each row are exactly the two child control nets.
// This tightens the enclosure for oscillating high-order coefficients.
fn hull(mut a: [f64; MAX + 1], n: usize, depth: usize) -> f64 {
    if depth == 0 || n < 3 {
        return a[..=n].iter().fold(0_f64, |e, x| e.max(x.abs()));
    }
    let mut left = [0.; MAX + 1];
    let mut right = left;
    for row in 0..=n {
        left[row] = a[0];
        right[n - row] = a[n - row];
        for i in 0..n - row {
            a[i] = 0.5 * a[i] + 0.5 * a[i + 1];
        }
    }
    hull(left, n, depth - 1).max(hull(right, n, depth - 1))
}

// A positive definite band solve. Reject poorly conditioned proposals.
fn solve(a: &mut [f64], r: &mut [Point], k: usize) -> Option<()> {
    let n = r.len();
    let at = |i: usize, j: usize| i * (k + 1) + i - j;
    for i in 0..n {
        for j in i.saturating_sub(k)..=i {
            let mut z = a[at(i, j)];
            for m in i.saturating_sub(k)..j {
                z -= a[at(i, m)] * a[at(j, m)];
            }
            if i == j {
                if !z.is_finite() || z <= 1e-15 {
                    return None;
                }
                a[at(i, i)] = z.sqrt();
            } else {
                a[at(i, j)] = z / a[at(j, j)];
            }
        }
        for d in 0..3 {
            for j in i.saturating_sub(k)..i {
                r[i][d] -= a[at(i, j)] * r[j][d];
            }
            r[i][d] /= a[at(i, i)];
        }
    }
    for i in (0..n).rev() {
        for d in 0..3 {
            for j in i + 1..n.min(i + k + 1) {
                r[i][d] -= a[at(j, i)] * r[j][d];
            }
            r[i][d] /= a[at(i, i)];
        }
    }
    Some(())
}

fn fit(
    t: &[f64],
    p: usize,
    source: &[Point],
    u: &[f64],
    k: usize,
    out: &mut [Point],
    errors: &mut [Point],
    audit: bool,
) -> Option<()> {
    if !valid(t, p) || !valid(u, k) || t.first() != u.first() || t.last() != u.last() {
        return None;
    }
    let n = out.len();
    let q = p.max(k);
    let mut a = vec![0.; n * (k + 1)];
    let mut rhs = vec![[0.; 3]; n];
    let mut x = [0.; (MAX + 1) * (MAX + 1)];
    let mut y = x;
    let mut rows = Vec::new();
    let mut data = Vec::new();
    let mut spans = Vec::new();
    if !audit {
        out[0] = source[0];
        out[n - 1] = source[source.len() - 1];
    }
    // Candidate breaks must be a subset of the source breaks. extract
    // rejects any interval straddling an unaccounted interior knot.
    for (h, w) in t.windows(2).enumerate() {
        if w[0] == w[1] {
            continue;
        }
        let i = extract(t, p, q, w[0], w[1], false, &mut x)?;
        let j = extract(u, k, q, w[0], w[1], false, &mut y)?;
        spans.push((h, j));
        for b in 0..=q {
            let mut z = [0.; 3];
            for l in 0..=p {
                for d in 0..3 {
                    z[d] += x[b * (p + 1) + l] * source[i + l][d];
                }
            }
            let v = &y[b * (k + 1)..(b + 1) * (k + 1)];
            rows.extend_from_slice(v);
            data.push(z);
            if audit {
                continue;
            }
            for l in 0..=k {
                if j + l == 0 || j + l == n - 1 {
                    for d in 0..3 {
                        z[d] -= v[l] * out[j + l][d];
                    }
                }
            }
            for l in 0..=k {
                let row = j + l;
                if row == 0 || row == n - 1 {
                    continue;
                }
                for d in 0..3 {
                    rhs[row][d] += v[l] * z[d];
                }
                for m in 0..=l {
                    if j + m > 0 {
                        a[row * (k + 1) + l - m] += v[l] * v[m];
                    }
                }
            }
        }
    }
    if !audit {
        a[0] = 1.;
        a[(n - 1) * (k + 1)] = 1.;
        solve(&mut a, &mut rhs, k)?;
        out[1..n - 1].copy_from_slice(&rhs[1..n - 1]);
    }
    errors.fill([0.; 3]);
    for (r, (h, j)) in spans.into_iter().enumerate() {
        let mut diff = [[0.; MAX + 1]; 3];
        for b in r * (q + 1)..(r + 1) * (q + 1) {
            let mut z = data[b];
            for l in 0..=k {
                for d in 0..3 {
                    z[d] -= rows[b * (k + 1) + l] * out[j + l][d];
                }
            }
            for d in 0..3 {
                if !z[d].is_finite() {
                    return None;
                }
                diff[d][b - r * (q + 1)] = z[d];
            }
        }
        for d in 0..3 {
            errors[h][d] = hull(diff[d], q, if q > 5 { 2 } else { 1 });
        }
    }
    Some(())
}

// Caller supplies nt,nu knots, nt-p-1 input, nu-k-1 output triples,
// and nt-1 writable error triples. Distinct, aligned contiguous buffers.
// Audit mode checks the exact decimal roundtrip supplied in out.
#[no_mangle]
unsafe extern "C" fn trim_seam(
    nt: usize,
    p: usize,
    t: *const f64,
    src: *const Point,
    nu: usize,
    k: usize,
    u: *const f64,
    out: *mut Point,
    errors: *mut Point,
    audit: bool,
) -> bool {
    if !(1..=MAX).contains(&p)
        || !(1..=MAX).contains(&k)
        || !(2 * p + 2..=1000000).contains(&nt)
        || !(2 * k + 2..=1000000).contains(&nu)
        || t.is_null()
        || u.is_null()
        || src.is_null()
        || out.is_null()
        || errors.is_null()
    {
        return false;
    }
    unsafe {
        fit(
            slice::from_raw_parts(t, nt),
            p,
            slice::from_raw_parts(src, nt - p - 1),
            slice::from_raw_parts(u, nu),
            k,
            slice::from_raw_parts_mut(out, nu - k - 1),
            slice::from_raw_parts_mut(errors, nt - 1),
            audit,
        )
        .is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elevated_line_on_unequal_spans() {
        let t = [0., 0., 0., 0.2, 0.2, 1., 1., 1.];
        let src = [0., 0.1, 0.2, 0.6, 1.].map(|x| [x, 2. * x, 1.]);
        let mut out = [[0.; 3]; 2];
        let mut err = [[0.; 3]; 7];
        fit(&t, 2, &src, &[0., 0., 1., 1.], 1, &mut out, &mut err, false).unwrap();
        assert_eq!(out, [src[0], src[4]]);
        assert!(err.iter().flatten().all(|x| *x < 1e-14));
    }

    #[test]
    fn endpoints_do_not_certify_the_span() {
        let t = [0., 0., 0., 1., 1., 1.];
        let mut src = [[0.; 3]; 3];
        src[1][2] = 0.02;
        let mut out = [[0.; 3]; 2];
        let mut err = [[0.; 3]; 5];
        fit(&t, 2, &src, &[0., 0., 1., 1.], 1, &mut out, &mut err, true).unwrap();
        assert_eq!(err[2][2], 0.02);
        src[1][2] = f64::NAN;
        assert!(fit(&t, 2, &src, &[0., 0., 1., 1.], 1, &mut out, &mut err, true).is_none());
    }

    #[test]
    fn refuse_unresolved_knot() {
        let mut err = [[0.; 3]; 3];
        let mut out = [[0.; 3]; 3];
        assert!(fit(
            &[0., 0., 1., 1.],
            1,
            &[[0.; 3]; 2],
            &[0., 0., 0.5, 1., 1.],
            1,
            &mut out,
            &mut err,
            false
        )
        .is_none());
    }
}

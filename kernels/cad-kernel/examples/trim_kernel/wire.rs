//! Sufficient conditions for a simple ring of clamped polynomial pcurves.
//! Only avoids speculative lifts. The final shared edges and faces are
//! still built and validated by OCCT. See TrimConstruction.injectiveSpan.
type P = [f64; 2];
type Span = [P; 4];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn unit(v: P) -> P {
    let d = dot(v, v).sqrt();
    [v[0] / d, v[1] / d]
}

// A separating line through a joint. Every pole other than the
// joint itself lies strictly on its own side. Bezier convexity then
// excludes another meeting even for different one-sided derivatives.
fn joint(a: &Span, b: &Span, eps: f64) -> bool {
    if a[3] != b[0] {
        return false;
    }
    let left = unit(sub(a[3], a[2]));
    let right = unit(sub(b[1], b[0]));
    let n = unit([left[0] + right[0], left[1] + right[1]]);
    a[..3].iter().all(|&p| dot(n, sub(a[3], p)) > eps)
        && b[1..].iter().all(|&p| dot(n, sub(p, b[0])) > eps)
}

fn simple(spans: &[Span]) -> bool {
    let count = spans.len();
    if count < 3 || spans.iter().flatten().flatten().any(|x| !x.is_finite()) {
        return false;
    }
    let scale = spans
        .iter()
        .flatten()
        .flatten()
        .fold(1_f64, |m, x| m.max(x.abs()));
    let eps = scale * 1e-11;
    let mut bounds = Vec::with_capacity(count);
    for (i, a) in spans.iter().enumerate() {
        let n = unit(sub(a[3], a[0]));
        if !a.windows(2).all(|w| dot(n, sub(w[1], w[0])) > eps)
            || !joint(a, &spans[(i + 1) % count], eps)
        {
            return false;
        }
        let mut lo = a[0];
        let mut hi = a[0];
        for p in &a[1..] {
            for d in 0..2 {
                lo[d] = lo[d].min(p[d]);
                hi[d] = hi[d].max(p[d]);
            }
        }
        bounds.push((lo, hi, i));
    }
    // Sweep hull boxes along u. Stop early on uncertainty or a long
    // active list (e.g. thousands of spans on one vertical line).
    bounds.sort_unstable_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut budget = count.saturating_mul(64);
    for (k, &(lo, hi, i)) in bounds.iter().enumerate() {
        for &(other, end, j) in &bounds[k + 1..] {
            if other[0] > hi[0] + eps {
                break;
            }
            if budget == 0 {
                return false;
            }
            budget -= 1;
            if i.abs_diff(j) == 1 || i.abs_diff(j) == count - 1 {
                continue;
            }
            if other[1] <= hi[1] + eps && lo[1] <= end[1] + eps {
                return false;
            }
        }
    }
    true
}

/// # Safety
/// Provide n contiguous, aligned cubic Bezier spans in traversal order.
#[no_mangle]
pub unsafe extern "C" fn trim_simple_wire(n: usize, spans: *const Span) -> bool {
    n >= 3 && simple(unsafe { std::slice::from_raw_parts(spans, n) })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ring(p: [P; 4]) -> [Span; 4] {
        std::array::from_fn(|i| {
            let a = p[i];
            let b = p[(i + 1) % 4];
            [
                a,
                std::array::from_fn(|k| (2. * a[k] + b[k]) / 3.),
                std::array::from_fn(|k| (a[k] + 2. * b[k]) / 3.),
                b,
            ]
        })
    }
    #[test]
    fn clearance_and_crossings() {
        let [a, b, c, d] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        let mut spans = ring([a, b, c, d]);
        assert!(simple(&spans));
        assert!(!simple(&ring([a, c, b, d])));
        spans[0][2] = [0., 0.];
        assert!(!simple(&spans));
        spans[0][2] = [0.8, 2.];
        spans[0][1] = [0.2, 2.];
        assert!(!simple(&spans));
    }
}

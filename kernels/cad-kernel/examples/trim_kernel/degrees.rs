//! Choose a strip decomposition using estimates of local polynomial degree.
//! Each proposed seam must meet the stricter degree on BOTH adjacent strips.
use std::slice;

// First/end occupied column, occupied count, longitudinal/transverse
// degrees, corresponding seam degrees and cost to cut BEFORE this row.
// Zero cut cost means forbidden. Zero-count rows have no geometry.
type Row = [usize; 8];

fn plan(rows: &[Row], out: &mut [[usize; 3]]) -> Option<usize> {
    let n = rows.len();
    let mut best = vec![usize::MAX; n + 1];
    best[0] = 0;
    for j in 1..=n {
        if j < n && rows[j][7] == 0 {
            continue;
        }
        let (mut lo, mut hi, mut used) = (usize::MAX, 0usize, 0usize);
        let (mut p, mut q) = (0, 0);
        for i in (0..j).rev() {
            let [a, b, count, x, y, s, t, fee] = rows[i];
            if count > 0 {
                lo = lo.min(a);
                hi = hi.max(b);
                used += count;
                p = p.max(x);
                q = q.max(y);
            }
            if used == 0 || best[i] == usize::MAX {
                continue;
            }
            let l = if i == 0 { 0 } else { s };
            let r = if i == 0 { 0 } else { t };
            let d = p.max(l).max(if j == n { 0 } else { rows[j - 1][5] });
            let e = q.max(r).max(if j == n { 0 } else { rows[j - 1][6] });
            // Unused controls still require references after interning.
            let area = (j - i) * (hi - lo);
            let cost = (d * (j - i) + 1) * (e * (hi - lo) + 1) - (area - used) * d * e * 7 / 8;
            let total = best[i]
                .checked_add(cost)?
                .checked_add(if i == 0 { 0 } else { fee })?;
            if total <= best[j] {
                best[j] = total;
                out[j - 1] = [i, d, e];
            }
        }
    }
    (best[n] != usize::MAX).then_some(best[n])
}

// Caller owns disjoint n-row input and output. Limit both grid dimensions
// and degrees before combining them in the machine-sized cost expression.
#[no_mangle]
unsafe extern "C" fn trim_degree_plan(n: usize, data: *const Row, out: *mut [usize; 3]) -> usize {
    if usize::BITS < 64 || !(1..=8192).contains(&n) || data.is_null() || out.is_null() {
        return 0;
    }
    let rows = unsafe { slice::from_raw_parts(data, n) };
    for &[a, b, count, p, q, s, t, _] in rows {
        if a > b
            || b > 8192
            || count > b - a
            || p > s
            || q > t
            || s > 12
            || t > 12
            || (count > 0 && (p == 0 || q == 0))
        {
            return 0;
        }
    }
    plan(rows, unsafe { slice::from_raw_parts_mut(out, n) }).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degrees_and_two_sided_seam() {
        let mut rows = [[0, 20, 20, 2, 2, 2, 2, 1]; 6];
        for row in &mut rows[3..] {
            row[3..7].fill(7);
        }
        let mut pred = [[0; 3]; 6];
        assert_eq!(plan(&rows, &mut pred), Some(7 * 41 + 22 * 141 + 1));
        assert_eq!(pred[5], [3, 7, 7]);
        rows[2][5..7].fill(7);
        plan(&rows, &mut pred);
        assert_ne!(pred[5], [3, 7, 7]);
        for row in &mut rows {
            row[7] = 0;
        }
        assert_eq!(plan(&rows, &mut pred), Some(43 * 141));
    }
}

//! Minimum-cost rectangular bands on an existing knot grid.
//! See PatchPartition.lean for the two Bellman conditions. Rows contain
//! [span weight, first occupied column, end column, legal cut after row].
//! Column limits are cumulative knot weights, so empty margins cost nothing.
use std::slice;

fn plan(rows: &[[usize; 4]], charge: usize, pred: &mut [usize]) -> Option<usize> {
    let n = rows.len();
    let mut d = vec![usize::MAX; n + 1];
    d[0] = 0;
    for j in 1..=n {
        if rows[j - 1][3] == 0 && j != n {
            continue;
        }
        let (mut lo, mut hi, mut height) = (usize::MAX, 0, 0usize);
        for i in (0..j).rev() {
            let [w, l, r, _] = rows[i];
            if w == 0 || r < l {
                return None;
            }
            if r > l {
                lo = lo.min(l);
                hi = hi.max(r);
            }
            height = height.checked_add(w)?;
            if d[i] == usize::MAX {
                continue;
            }
            let width = if hi == 0 {
                0
            } else {
                (hi - lo).checked_add(1)?
            };
            let cost = height
                .checked_add(1)?
                .checked_mul(width)?
                .checked_add(charge)?;
            let total = d[i].checked_add(cost)?;
            // Prefer the earliest predecessor for stable ties.
            if total <= d[j] {
                d[j] = total;
                pred[j - 1] = i;
            }
        }
    }
    (d[n] != usize::MAX).then_some(d[n])
}

// Caller supplies disjoint n-by-4 input and n-element output buffers.
// Zero signals an invalid or overflowing plan. A positive charge keeps
// valid results positive even for empty masks.
#[no_mangle]
unsafe extern "C" fn trim_partition(
    n: usize,
    charge: usize,
    rows: *const [usize; 4],
    pred: *mut usize,
) -> usize {
    if n == 0 || n > 8192 || charge == 0 || rows.is_null() || pred.is_null() {
        return 0;
    }
    let data = unsafe { slice::from_raw_parts(rows, n) };
    let out = unsafe { slice::from_raw_parts_mut(pred, n) };
    plan(data, charge, out).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn includes_seam_cost_and_forbidden_cuts() {
        let mut pred = [0; 3];
        let mut rows = [[5, 0, 5, 1], [5, 0, 5, 1], [5, 20, 25, 1]];
        assert_eq!(plan(&rows, 20, &mut pred), Some(142));
        assert_eq!(pred[2], 2);
        assert_eq!(plan(&rows, 500, &mut pred), Some(916));
        assert_eq!(pred[2], 0);
        rows[1][3] = 0;
        assert_eq!(plan(&rows, 20, &mut pred), Some(362));
        assert_eq!(pred[2], 1);
        assert_eq!(plan(&[[usize::MAX, 0, 2, 1]], 1, &mut pred), None);
        assert_eq!(plan(&[[1, 0, usize::MAX, 1]], 1, &mut pred), None);
    }
}

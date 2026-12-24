//! Largest trim-free rectangle by number of removable tensor poles.
//! InteriorPatch.lean: a degree-k pole uses its entire k+2 knot window.
use std::slice;

// Bounds mark the first and past-the-last occurrence of each distinct
// knot. A rectangle [a,b] may change just first(a)..past(b)-k-1.
fn width(bounds: &[[usize; 2]], a: usize, b: usize, k: usize) -> usize {
    bounds[b][1]
        .saturating_sub(bounds[a][0])
        .saturating_sub(k + 1)
}

fn best(free: &[u8], x: &[[usize; 2]], y: &[[usize; 2]], k: usize, l: usize) -> [usize; 5] {
    let n = y.len() - 1;
    let mut start = vec![0; n];
    let mut stack = Vec::<(usize, usize)>::with_capacity(n);
    let mut winner = [0; 5];
    // Each column remembers the first row after its last obstruction.
    // Extending a free rectangle never decreases its removable width,
    // so only maximal horizontal runs need be priced for each height.
    for (i, row) in free.chunks_exact(n).enumerate() {
        for j in 0..=n {
            let top = if j == n || row[j] == 0 {
                i + 1
            } else {
                start[j]
            };
            if j < n {
                start[j] = top;
            }
            let mut left = j;
            while let Some(&(a, b)) = stack.last() {
                if a >= top {
                    break;
                }
                stack.pop();
                let w = width(x, a, i + 1, k);
                let h = width(y, b, j, l);
                if w > 0 && h > 0 {
                    winner = winner.max([w * h, a, i + 1, b, j]);
                }
                left = b;
            }
            if top <= i && stack.last().is_none_or(|&(a, _)| a != top) {
                stack.push((top, left));
            }
        }
    }
    winner
}

// Caller provides a contiguous byte per cell, nx+1 and ny+1 pairs of
// knot offsets, and a separate five-word result buffer.
#[no_mangle]
unsafe extern "C" fn trim_inlay(
    nx: usize,
    ny: usize,
    k: usize,
    l: usize,
    mask: *const u8,
    x: *const [usize; 2],
    y: *const [usize; 2],
    out: *mut usize,
) -> bool {
    if !(1..=8192).contains(&nx)
        || !(1..=8192).contains(&ny)
        || !(1..=12).contains(&k)
        || !(1..=12).contains(&l)
        || mask.is_null()
        || x.is_null()
        || y.is_null()
        || out.is_null()
    {
        return false;
    }
    let (free, x, y) = unsafe {
        (
            slice::from_raw_parts(mask, nx * ny),
            slice::from_raw_parts(x, nx + 1),
            slice::from_raw_parts(y, ny + 1),
        )
    };
    for (t, d) in [(x, k), (y, l)] {
        let mut last = 0;
        for &[a, b] in t {
            if a != last || b <= a || b - a > d + 1 {
                return false;
            }
            last = b;
        }
    }
    if x[nx][1].checked_mul(y[ny][1]).is_none() {
        return false;
    }
    let result = best(free, x, y, k, l);
    unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), out, 5) }
    true
}

#[test]
fn compare_all_masks() {
    let x = [[0, 3], [3, 5], [5, 6], [6, 9]];
    let y = [[0, 2], [2, 3], [3, 4], [4, 5], [5, 7]];
    for bits in 0..4096 {
        let mask: Vec<u8> = (0..12).map(|b| ((bits >> b) & 1) as u8).collect();
        let mut exhaustive = [0; 5];
        for a in 0..3 {
            for b in a + 1..=3 {
                for c in 0..4 {
                    for d in c + 1..=4 {
                        let s = width(&x, a, b, 2) * width(&y, c, d, 1);
                        if s > 0 && (a..b).all(|i| (c..d).all(|j| mask[4 * i + j] != 0)) {
                            exhaustive = exhaustive.max([s, a, b, c, d]);
                        }
                    }
                }
            }
        }
        assert_eq!(best(&mask, &x, &y, 2, 1), exhaustive);
    }
}

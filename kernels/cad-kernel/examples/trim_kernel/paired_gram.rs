//! One axis of PairedGram.cell. Encode only overlapping basis pairs.
//! The two sparse factors are later contracted through the 2-D mask.
use std::slice;

fn products(
    n: usize,
    w: usize,
    starts: &[usize],
    values: &[f64],
    codes: &mut [usize],
    out: &mut [f64],
) -> bool {
    let band = 2 * w - 1;
    if n < w || n.checked_mul(band).is_none() {
        return false;
    }
    for (row, &first) in starts.iter().enumerate() {
        if first > n - w {
            return false;
        }
        let a = &values[row * w..(row + 1) * w];
        for i in 0..w {
            let base = (first + i) * band + (w - 1 - i);
            for j in 0..w {
                let h = (row * w + i) * w + j;
                // Decode with r = code / band, c = r + code % band - (w - 1).
                codes[h] = base + j;
                out[h] = a[i] * a[j];
                if !out[h].is_finite() {
                    return false;
                }
            }
        }
    }
    true
}

/// # Safety
/// Caller supplies aligned, contiguous, disjoint buffers. For m rows
/// provide m starts, m*w values, and m*w*w writable codes and products.
#[no_mangle]
pub unsafe extern "C" fn trim_gram_pairs(
    n: usize,
    w: usize,
    m: usize,
    starts: *const usize,
    values: *const f64,
    codes: *mut usize,
    out: *mut f64,
) -> bool {
    if !(1..=13).contains(&w) || m == 0 || m > isize::MAX as usize / 8 / w / w {
        return false;
    }
    unsafe {
        products(
            n,
            w,
            slice::from_raw_parts(starts, m),
            slice::from_raw_parts(values, m * w),
            slice::from_raw_parts_mut(codes, m * w * w),
            slice::from_raw_parts_mut(out, m * w * w),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlap_has_one_code() {
        let mut ids = [0; 8];
        let mut out = [0.; 8];
        assert!(products(
            3,
            2,
            &[0, 1],
            &[0.75, 0.25, 0.5, 0.5],
            &mut ids,
            &mut out
        ));
        assert_eq!(ids, [1, 2, 3, 4, 4, 5, 6, 7]);
        assert_eq!(
            out,
            [0.5625, 0.1875, 0.1875, 0.0625, 0.25, 0.25, 0.25, 0.25]
        );
    }

    #[test]
    fn reject_invalid_support_and_overflow() {
        for (n, first, value) in [(2, 1, 1.), (usize::MAX, 0, 1.), (2, 0, f64::MAX)] {
            assert!(!products(
                n,
                2,
                &[first],
                &[value, 1.],
                &mut [0; 4],
                &mut [0.; 4]
            ));
        }
    }
}

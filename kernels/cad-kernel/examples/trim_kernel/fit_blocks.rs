// Connected components of the nonzero site-to-pole incidence graph.
// Keep only a representative site per pole. Labels are original row
// indices, so unused poles never need component labels of their own.
fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

fn label(ptr: &[usize], col: &[usize], poles: usize, parent: &mut [usize]) -> bool {
    if ptr.len() != parent.len() + 1 || ptr[0] != 0 || ptr[parent.len()] != col.len() {
        return false;
    }
    let mut owner = vec![usize::MAX; poles];
    let mut size = vec![1usize; parent.len()];
    for (i, span) in ptr.windows(2).enumerate() {
        parent[i] = i;
        let Some(entries) = col.get(span[0]..span[1]) else {
            return false;
        };
        for &j in entries {
            let Some(site) = owner.get_mut(j) else {
                return false;
            };
            if *site == usize::MAX {
                *site = i;
                continue;
            }
            let mut a = root(parent, *site);
            let mut b = root(parent, i);
            if a == b {
                continue;
            }
            if size[a] < size[b] {
                std::mem::swap(&mut a, &mut b);
            }
            parent[b] = a;
            size[a] += size[b];
        }
    }
    for i in 0..parent.len() {
        parent[i] = root(parent, i);
    }
    true
}

/// # Safety
/// Provide disjoint, aligned buffers of rows+1 CSR offsets, nnz column
/// indices and rows writable labels. Columns are zero-based.
#[no_mangle]
pub unsafe extern "C" fn trim_fit_blocks(
    rows: usize,
    poles: usize,
    nnz: usize,
    ptr: *const usize,
    col: *const usize,
    out: *mut usize,
) -> bool {
    if rows == 0 || ptr.is_null() || col.is_null() || out.is_null() {
        return false;
    }
    unsafe {
        label(
            std::slice::from_raw_parts(ptr, rows + 1),
            std::slice::from_raw_parts(col, nnz),
            poles,
            std::slice::from_raw_parts_mut(out, rows),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_site_connects_two_groups() {
        let mut r = [0; 5];
        assert!(label(&[0, 2, 3, 4, 4, 6], &[0, 0, 1, 2, 1, 0], 4, &mut r));
        assert_eq!(r[0], r[1]);
        assert_eq!(r[4], r[1]);
        assert_ne!(r[2], r[1]);
        assert_ne!(r[3], r[2]);
        assert_ne!(r[3], r[0]);
    }

    #[test]
    fn malformed_incidence() {
        let mut r = [0; 2];
        assert!(!label(&[0, 1, 1], &[2], 2, &mut r));
        assert!(!label(&[0, 2, 1], &[0], 2, &mut r));
        assert!(!label(&[1, 1, 1], &[0], 2, &mut r));
    }
}

//! Undivided contact point of a translating, rotating extrusion.
//! See RulingContact.ruling and RulingContact.placement.
fn place(p: [f64; 4], z: [f64; 3], g: f64, d: f64, pose: &[f64; 12]) -> [f64; 4] {
    let h = p[3] * d;
    let m = [
        p[0] * d - z[0] * g,
        p[1] * d - z[1] * g,
        p[2] * d - z[2] * g,
    ];
    let mut result = [0., 0., 0., h];
    for j in 0..3 {
        result[j] = m[0] * pose[j + 3] + m[1] * pose[j + 6] + m[2] * pose[j + 9] + h * pose[j];
    }
    result
}

/// Evaluate the tensor grid without dividing through a possible pole.
///
/// # Safety
/// Buffers are aligned, contiguous and disjoint. The axis has three
/// entries. There are nu source points, nt poses and nu*nt entries
/// in each of g, d and out, with time varying fastest. The output
/// buffer is writable. All lengths fit in isize bytes.
#[no_mangle]
pub unsafe extern "C" fn trim_ruling_grid(
    nu: usize,
    nt: usize,
    points: *const [f64; 4],
    axis: *const [f64; 3],
    poses: *const [f64; 12],
    g: *const f64,
    d: *const f64,
    out: *mut [f64; 4],
) {
    for i in 0..nu {
        for j in 0..nt {
            let k = i * nt + j;
            out.add(k).write(place(
                *points.add(i),
                *axis,
                *g.add(k),
                *d.add(k),
                &*poses.add(j),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rational_ruling_and_zero_pivot() {
        let pose = [4., 5., 6., 0., 1., 0., -1., 0., 0., 0., 0., 1.];
        // P/W=(1,2,3), v=-G/(WD)=-2 along Y.
        assert_eq!(
            place([2., 4., 6., 2.], [0., 1., 0.], 12., 3., &pose),
            [24., 36., 54., 6.]
        );
        assert_eq!(
            place([2., 4., 6., 2.], [0., 1., 0.], 12., 0., &pose),
            [12., 0., 0., 0.]
        );
    }
}

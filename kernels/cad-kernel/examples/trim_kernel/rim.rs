//! RimBands.lean. Half-open grid windows in bottom, right, top, left
//! order. A chart is eligible only with four cyclic crossings.
type Rect = [usize; 4];

fn layout([w, h, a, b, c, d]: [usize; 6], swap: bool, cuts: Rect) -> Option<[Rect; 4]> {
    if !(0 < a && a < b && b < w && 0 < c && c < d && d < h)
        || cuts.iter().any(|&i| i >= 4)
        || (0..4).any(|i| cuts[(i + 1) % 4] != (cuts[i] + 1) % 4)
    {
        return None;
    }
    let bands = if swap {
        [[0, w, 0, c], [b, w, c, d], [0, w, d, h], [0, a, c, d]]
    } else {
        [[a, b, 0, c], [b, w, 0, h], [a, b, d, h], [0, a, 0, h]]
    };
    let mut area = (b - a).checked_mul(d - c)?;
    for [x, y, s, t] in bands {
        area = area.checked_add((y - x).checked_mul(t - s)?)?;
    }
    (area == w.checked_mul(h)?).then_some(bands)
}

// The inputs are knot-span indices. Output holds four disjoint windows
// and, per band, its outgoing and incoming spoke plus the opposite user.
#[no_mangle]
unsafe extern "C" fn trim_rim(
    dims: *const [usize; 6],
    axis: usize,
    cuts: *const Rect,
    out: *mut [[usize; 7]; 4],
) -> bool {
    if dims.is_null() || cuts.is_null() || out.is_null() || axis > 1 {
        return false;
    }
    let Some(windows) = layout(unsafe { *dims }, axis == 1, unsafe { *cuts }) else {
        return false;
    };
    let rows = std::array::from_fn(|i| {
        let [a, b, c, d] = windows[i];
        [a, b, c, d, i, (i + 1) % 4, (i + 3) % 4]
    });
    unsafe { out.write(rows) }
    true
}

#[test]
fn cells_and_spokes() {
    for swap in [true, false] {
        for a in 1..6 {
            for d in 2..7 {
                let r = layout([7, 7, a, 6, 1, d], swap, [3, 0, 1, 2]).unwrap();
                for i in 0..7 {
                    for j in 0..7 {
                        let n = r
                            .iter()
                            .filter(|&&[x, y, s, t]| x <= i && i < y && s <= j && j < t)
                            .count();
                        assert_eq!(
                            n,
                            usize::from(!((a..6).contains(&i) && (1..d).contains(&j)))
                        );
                    }
                }
            }
        }
    }
    assert!(layout([7, 7, 1, 6, 1, 5], false, [0, 2, 1, 3]).is_none());
    assert!(layout([7, 7, 1, 6, 1, 5], false, [0, 1, 1, 3]).is_none());
    assert!(layout([usize::MAX, 7, 1, 6, 1, 5], true, [0, 1, 2, 3]).is_none());
}

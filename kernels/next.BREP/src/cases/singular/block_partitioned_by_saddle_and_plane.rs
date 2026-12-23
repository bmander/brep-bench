//! The block [−1, 1] × [−1, 1] × [−2, 2] cut by the saddle z = xy and by z = 0 into six solids, kept in
//! place side by side. The kernel's surface split takes planes and quadrics, so the saddle's cut is
//! made with the solid under it (over a wider square, from below the block, its top the bilinear patch
//! on its four corners): the block less it and the block in common with it. Each of the two is then
//! split by the plane.
use crate::solids::boolean::{common, cut};
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{
    loft_profile_brep, make_box_brep, split_solid_by_plane, BrepSolid,
};

pub fn build() -> Result<Vec<BrepSolid>, Refusal> {
    let block = make_box_brep(p(-1.0, -1.0, -2.0), 2.0, 2.0, 4.0)?;
    let end = |x: f64| {
        polygon(&[p(x, -1.5, -5.0), p(x, 1.5, -5.0), p(x, 1.5, 1.5 * x), p(x, -1.5, -1.5 * x)])
    };
    let under = loft_profile_brep(&[end(-1.5)?, end(1.5)?])?;
    let mut pieces = Vec::new();
    for part in [cut(&block, &under)?, common(&block, &under)?] {
        let (below, above) = split_solid_by_plane(&part, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0))?;
        pieces.extend([below, above]);
    }
    Ok(pieces)
}

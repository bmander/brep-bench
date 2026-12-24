//! A loft through three level sections about the z axis, each a rectangle with a round hole: 40 × 40
//! and 10 at z = 0, 30 × 22 and 5 at z = 12, 44 × 42 and 12 at z = 36. It is ruled from each section
//! to the next, so each two neighbors are lofted with their holes (`loft_profile_with_holes`), and
//! the two lofts are joined at the middle section.
use crate::solids::boolean::union;
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{loft_profile_with_holes, make_circle, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut sections = Vec::new();
    for (z, a, b, r) in [(0.0, 20.0, 20.0, 10.0), (12.0, 15.0, 11.0, 5.0), (36.0, 22.0, 21.0, 12.0)] {
        let rectangle = polygon(&[p(-a, -b, z), p(a, -b, z), p(a, b, z), p(-a, b, z)])?;
        sections.push(vec![rectangle, vec![make_circle(p(0.0, 0.0, z), p(0.0, 0.0, 1.0), r)?]]);
    }
    Ok(union(&loft_profile_with_holes(&sections[..2])?, &loft_profile_with_holes(&sections[1..])?)?)
}

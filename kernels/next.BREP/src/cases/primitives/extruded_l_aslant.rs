//! The L through (0, 0), (24, 0), (24, 8), (6, 8), (6, 20), (0, 20) with the rectangular window from
//! (12, 2) to (20, 6) in it, extruded along the vector (5, 9, 12), which leans from the section's
//! normal.
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{extrude_profile_with_holes, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let l = [(0.0, 0.0), (24.0, 0.0), (24.0, 8.0), (6.0, 8.0), (6.0, 20.0), (0.0, 20.0)];
    let window = [(12.0, 2.0), (20.0, 2.0), (20.0, 6.0), (12.0, 6.0)];
    let (l, window) = (polygon(&l.map(|(x, y)| p(x, y, 0.0)))?, polygon(&window.map(|(x, y)| p(x, y, 0.0)))?);
    let along = p(5.0, 9.0, 12.0);
    Ok(extrude_profile_with_holes(&l, &[window], along, along.length())?)
}

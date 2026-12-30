//! The annulus revolved on the "not-a-knot" spline, grown by 0.25 to its parallel body.
use crate::solids::offset::parallel;
use crate::solids::revolved_wall::{annulus, interpolated_wall};
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(parallel(&annulus(interpolated_wall()?)?, 0.25)?)
}

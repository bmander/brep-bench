//! An annular sector screwed into its own path.

use crate::sweep::ring_sector;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

/// The quarter of the hollow cylinder 2 ≤ ρ ≤ 5, 0 ≤ z ≤ 5 in the first quadrant, turned about
/// +z through a turn and a half while rising one unit per radian.
pub fn build() -> Result<Shape, Refusal> {
    let sector = ring_sector(2.0, 5.0, 0.0, 5.0, 0.0, 90.0)?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ);
    Ok(sweep_solid(
        &sector,
        &Motion::screw(axis, 2.0 * PI),
        0.0,
        3.0 * PI,
    )?)
}

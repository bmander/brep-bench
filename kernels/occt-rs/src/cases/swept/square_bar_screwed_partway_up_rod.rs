//! A thread stopped short: a bar screwed partway up a rod.

use crate::helpers::{box_corners, cylinder_z};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const LEAD: f64 = 6.0;
const START: f64 = -120.0;
const STOP: f64 = 600.0;

pub fn build() -> Result<Shape, Refusal> {
    let bar = box_corners(Pnt::new(4.0, -8.0, -1.0), Pnt::new(12.0, 8.0, 1.0))?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    let motion = Motion::screw(gp::OZ, LEAD);
    Ok(sweep_cut(
        &rod,
        &bar,
        &motion,
        START.to_radians(),
        STOP.to_radians(),
    )?)
}

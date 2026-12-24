//! A sealed helical tunnel: a box screwed inside a rod.

use crate::helpers::{box_corners, cylinder_z};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const LEAD: f64 = 4.0;
const START: f64 = 0.0;
const STOP: f64 = 720.0;

pub fn build() -> Result<Shape, Refusal> {
    let box_shape = box_corners(Pnt::new(2.5, -0.5, 2.0), Pnt::new(3.5, 0.5, 3.0))?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    let motion = Motion::screw(gp::OZ, LEAD);
    Ok(sweep_cut(
        &rod,
        &box_shape,
        &motion,
        START.to_radians(),
        STOP.to_radians(),
    )?)
}

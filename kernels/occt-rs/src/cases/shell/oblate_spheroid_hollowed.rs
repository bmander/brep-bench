//! The oblate spheroid of geometry/oblate-spheroid hollowed to a wall 1 thick with no opening: its surface
//! moved 1 inward along its normals is the cavity, facing in.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

const EQUATOR: f64 = 6.0;
const POLE: f64 = 3.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    hollow_closed(&spheroid(EQUATOR, POLE)?, THICKNESS)
}

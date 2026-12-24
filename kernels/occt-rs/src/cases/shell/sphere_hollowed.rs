//! A ball hollowed to a wall 1 thick with no opening (a closed cavity).

use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    hollow_closed(&sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?, THICKNESS)
}

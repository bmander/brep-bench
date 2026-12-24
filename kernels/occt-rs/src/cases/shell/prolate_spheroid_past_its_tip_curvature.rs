//! A prolate spheroid (polar radius 10, equatorial 4) hollowed with no opening to a wall `thickness`
//! thick, past the curvature limit at its tips: the cavity's ends come to points.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let t = param_f64("thickness", 2.0);
    hollow_closed(&spheroid(4.0, 10.0)?, t)
}

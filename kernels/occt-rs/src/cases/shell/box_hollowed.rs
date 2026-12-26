//! A box hollowed to a wall 1 thick with no opening (a closed cavity).

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

const SIZE: (f64, f64, f64) = (10.0, 8.0, 6.0);
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    hollow_closed(&box_from_origin(SIZE.0, SIZE.1, SIZE.2)?, THICKNESS)
}

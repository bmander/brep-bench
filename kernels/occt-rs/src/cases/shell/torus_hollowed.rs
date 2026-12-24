//! A torus hollowed to a wall 0.5 thick with no opening (a closed cavity).

use crate::helpers::*;
use crate::Refusal;
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const MAJOR: f64 = 6.0;
const MINOR: f64 = 2.0;
const THICKNESS: f64 = 0.5;

pub fn build() -> Result<Shape, Refusal> {
    hollow_closed(&MakeOneAxis::torus(MAJOR, MINOR).solid()?.into_shape(), THICKNESS)
}

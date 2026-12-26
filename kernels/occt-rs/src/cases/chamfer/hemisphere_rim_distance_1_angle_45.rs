//! The upper half of a ball of radius 5 about the origin, its rim (the circle of radius 5 at z = 0,
//! where its flat face meets the ball) chamfered 1 in on the flat face at 45° to it.
//!
//! The solid is its meridian turned about z (the hemisphere: the flat face out to the rim, the
//! ball's arc up to the pole, the axis), and the rim is chamfered by MakeChamfer's distance-angle
//! chamfer, which on these coaxial faces builds the chamfer's exact cone.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = revolved_meridian(&[(0.0, 0.0), (5.0, 0.0), (0.0, 5.0)], &[(1, 0.0)])?;
    rim_chamfer_da(&solid, 5.0, 0.0, 1.0, 45.0)
}

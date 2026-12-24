//! The upper half of a ball of radius 5 about the origin, its rim (the circle of radius 5 at z = 0)
//! chamfered by two distances: 5 on the flat face, the whole way to its centre, and 1 on the ball.
//!
//! The solid is its meridian turned about z (the flat face out to the rim, the ball's arc up to the
//! pole, the axis), and the rim is chamfered by MakeChamfer's two-distance chamfer, which on these
//! coaxial faces builds the chamfer's exact cone; the flat face it reaches across is gone, so the
//! cone runs from the origin.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = revolved_meridian(&[(0.0, 0.0), (5.0, 0.0), (0.0, 5.0)], &[(1, 0.0)])?;
    rim_chamfer_two_dist(&solid, 5.0, 0.0, 5.0, 1.0)
}

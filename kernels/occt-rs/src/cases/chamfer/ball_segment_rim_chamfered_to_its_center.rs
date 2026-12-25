//! The part of a ball of radius 5 about the origin below z = 3, the rim of its flat face (the
//! circle of radius 4 at z = 3) chamfered by two distances: 4 on the flat face, the whole way to
//! its centre, and 1 on the ball.
//!
//! The solid is its meridian turned about z (the ball's arc from the south pole up to the rim, the
//! flat face in to the axis, the axis), and the rim is chamfered by MakeChamfer's two-distance
//! chamfer, which on these coaxial faces builds the chamfer's exact cone; the flat face it reaches
//! across is gone, so the cone runs up to its apex at (0, 0, 3).

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = revolved_meridian(&[(0.0, -5.0), (4.0, 3.0), (0.0, 3.0)], &[(0, 0.0)])?;
    rim_chamfer_two_dist(&solid, 4.0, 3.0, 4.0, 1.0)
}

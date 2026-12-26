//! A plate (radius 8, z from −6 to 0) with the ball of radius 5 about the origin standing in it,
//! the concave edge where the ball meets the plate's top (the circle of radius 5 at z = 0)
//! chamfered 1 out on the plate at 50° to it, filling the groove.
//!
//! The solid is its meridian turned about z (the plate and ball: the plate's foot, side and top in
//! to the ball, the ball's arc to the pole, the axis), and the rim is chamfered by MakeChamfer's
//! distance-angle chamfer, which on these coaxial faces builds the chamfer's exact cone.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = revolved_meridian(
        &[(0.0, -6.0), (8.0, -6.0), (8.0, 0.0), (5.0, 0.0), (0.0, 5.0)],
        &[(3, 0.0)],
    )?;
    rim_chamfer_da(&solid, 5.0, 0.0, 1.0, 50.0)
}

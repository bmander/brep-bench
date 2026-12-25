//! A ball of radius 5 about the origin standing in a conical seat (a plate of radius 8 from z = −6
//! to 5 hollowed above the cone z = 1 + ρ/2), the concave edge where the seat's cone meets the ball
//! (the circle of radius 4 at z = 3) chamfered 1 up the cone at 45° to it, filling the groove.
//!
//! The solid is its meridian turned about z (the seat and ball: the plate's foot and side, the
//! seat's cone down to the ball, the ball's arc to the pole, the axis), and the rim is chamfered by
//! MakeChamfer's distance-angle chamfer, which on these coaxial faces builds the chamfer's exact
//! cone.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = revolved_meridian(
        &[(0.0, -6.0), (8.0, -6.0), (8.0, 5.0), (4.0, 3.0), (0.0, 5.0)],
        &[(3, 0.0)],
    )?;
    rim_chamfer_da(&solid, 4.0, 3.0, 1.0, 45.0)
}

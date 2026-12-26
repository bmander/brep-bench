//! A frustum widening from radius 2 at z = 0 to radius 4 at z = 3, capped by the ball of radius 5
//! about the origin above z = 3, its rim (the circle of radius 4 at z = 3) chamfered 1 down the
//! cone at 60° to it, turned toward the axis.
//!
//! The solid is its meridian turned about z (the capped frustum: its foot, the cone up to the rim,
//! the ball's arc to the pole, the axis), and the rim is chamfered by MakeChamfer's distance-angle
//! chamfer, which on these coaxial faces builds the chamfer's exact cone.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = revolved_meridian(
        &[(0.0, 0.0), (2.0, 0.0), (4.0, 3.0), (0.0, 5.0)],
        &[(2, 0.0)],
    )?;
    rim_chamfer_da(&solid, 4.0, 3.0, 1.0, 60.0)
}

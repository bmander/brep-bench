//! A ball of radius 5 about the origin bored through along z by a hole of radius 2, its upper rim
//! (the circle of radius 2 at z = √21) chamfered by two distances: 2√21 down the bore, its whole
//! length, and 1 on the ball.
//!
//! The solid is its meridian turned about z (the bore's line, the ball's arc around the outside),
//! and the rim is chamfered by MakeChamfer's two-distance chamfer, which on these coaxial faces
//! builds the chamfer's exact cone; the bore it reaches down in full is gone, so the cone runs from
//! the lower rim.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let z = 21.0_f64.sqrt();
    let solid = revolved_meridian(&[(2.0, -z), (2.0, z)], &[(1, 0.0)])?;
    rim_chamfer_two_dist(&solid, 2.0, z, 2.0 * z, 1.0)
}

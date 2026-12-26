//! A spherical sector of the ball of radius 5 about the origin, inside the cone about +z of half
//! angle α, cos α = 5/13, its rim (where the cone meets the ball) chamfered 2 down the cone at 30°
//! to it, turned into the sector.
//!
//! The solid is its meridian turned about z (the sector: the cone's line from the apex to the rim,
//! the ball's arc to the pole, the axis), and the rim is chamfered by MakeChamfer's distance-angle
//! chamfer, which on these coaxial faces builds the chamfer's exact cone.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let (cos_a, sin_a) = (
        5.0 / 13.0,
        (13.0_f64.powi(2) - 5.0_f64.powi(2)).sqrt() / 13.0,
    );
    let rim = (5.0 * sin_a, 5.0 * cos_a);
    let solid = revolved_meridian(&[(0.0, 0.0), rim, (0.0, 5.0)], &[(1, 0.0)])?;
    rim_chamfer_da(&solid, rim.0, rim.1, 2.0, 30.0)
}

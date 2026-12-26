//! A conical sheet whose radius runs from 6 at z = 0 to 3 at z = 4, thickened by 1 along its normal away
//! from the axis.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{ConicalSurface, HSurface, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::TAU;
use std::sync::Arc;

const BOTTOM_RADIUS: f64 = 6.0;
const TOP_RADIUS: f64 = 3.0;
const HEIGHT: f64 = 4.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    // radius 6 at the cone's origin, narrowing as it rises: a negative half angle; v runs along the slant
    let half_angle = -(BOTTOM_RADIUS - TOP_RADIUS).atan2(HEIGHT);
    let cone: HSurface = Arc::new(Surface::Cone(ConicalSurface::new(Ax3::default(), half_angle, BOTTOM_RADIUS)?));
    let slant = (BOTTOM_RADIUS - TOP_RADIUS).hypot(HEIGHT);
    let sheet = MakeFace::surface_bounds(&cone, 0.0, TAU, 0.0, slant, 1e-7)?.face_result()?.clone();
    thicken(sheet.as_shape(), THICKNESS)
}

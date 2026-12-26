//! The torus of tube radius 2 about a middle circle of radius 6, its surface's inner half (no farther than
//! 6 from the axis), thickened by 1 away from the middle circle.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{HSurface, Surface, ToroidalSurface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

const MAJOR_RADIUS: f64 = 6.0;
const MINOR_RADIUS: f64 = 2.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    // v round the tube from pi/2 (its top) through pi (nearest the axis) to 3 pi/2 (its bottom); the
    // normal points away from the middle circle
    let torus: HSurface = Arc::new(Surface::Torus(ToroidalSurface::new(Ax3::default(), MAJOR_RADIUS, MINOR_RADIUS)?));
    let sheet = MakeFace::surface_bounds(&torus, 0.0, TAU, FRAC_PI_2, 1.5 * PI, 1e-7)?.face_result()?.clone();
    thicken(sheet.as_shape(), THICKNESS)
}

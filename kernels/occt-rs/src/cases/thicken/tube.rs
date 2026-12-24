//! The cylinder of radius 5 about the z axis from z = 0 to z = 10, one face closed around on itself,
//! thickened by 1 away from the axis.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{CylindricalSurface, HSurface, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::TAU;
use std::sync::Arc;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    // u over its whole period: one face, its seam at u = 0
    let cylinder: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(Ax3::default(), RADIUS)?));
    let sheet = MakeFace::surface_bounds(&cylinder, 0.0, TAU, 0.0, HEIGHT, 1e-7)?.face_result()?.clone();
    thicken(sheet.as_shape(), THICKNESS)
}

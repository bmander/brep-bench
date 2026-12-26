//! The half of the cylinder of radius 5 about the z axis where y >= 0, from z = 0 to z = 10, thickened by
//! 1.0 away from the axis.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{CylindricalSurface, HSurface, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    // u from 0 to pi is the half where y >= 0; the normal points away from the axis
    let cylinder: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(Ax3::default(), RADIUS)?));
    let sheet = MakeFace::surface_bounds(&cylinder, 0.0, PI, 0.0, HEIGHT, 1e-7)?.face_result()?.clone();
    thicken(sheet.as_shape(), THICKNESS)
}

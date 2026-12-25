//! The cap of the sphere of radius 10 about the origin where z >= 6, thickened by 2 away from the sphere's
//! centre.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{HSurface, SphericalSurface, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

const RADIUS: f64 = 10.0;
const FLOOR: f64 = 6.0;
const THICKNESS: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    // latitude v from where z = 6 to the pole
    let sphere: HSurface = Arc::new(Surface::Sphere(SphericalSurface::new(Ax3::default(), RADIUS)?));
    let v0 = (FLOOR / RADIUS).asin();
    let sheet = MakeFace::surface_bounds(&sphere, 0.0, TAU, v0, FRAC_PI_2, 1e-7)?.face_result()?.clone();
    thicken(sheet.as_shape(), THICKNESS)
}

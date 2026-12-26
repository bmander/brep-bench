//! A hemispherical sheet (the upper half of the sphere of radius 5 about the origin) thickened by 1
//! to each side.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{HSurface, SphericalSurface, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

const RADIUS: f64 = 5.0;
const EACH_SIDE: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    // latitude v from 0 (the equator) to pi/2 (the pole)
    let sphere: HSurface = Arc::new(Surface::Sphere(SphericalSurface::new(Ax3::default(), RADIUS)?));
    let sheet = MakeFace::surface_bounds(&sphere, 0.0, TAU, 0.0, FRAC_PI_2, 1e-7)?.face_result()?.clone();
    thicken_both_sides(sheet.as_shape(), EACH_SIDE, EACH_SIDE)
}

//! The upper half of a sphere of radius 5 thickened by 5 toward its center: MakeOffset's thickening
//! with the arc join. The sphere moved to its center shrinks to that point and drops out; the equator's
//! offset is the point, and the wall it sweeps closing on it is the flat disk the equator bounds.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{SphericalSurface, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let sphere = Arc::new(Surface::Sphere(SphericalSurface::new(
        Ax3::default(),
        RADIUS,
    )?));
    let sheet = MakeFace::surface_bounds(&sphere, 0.0, TAU, 0.0, FRAC_PI_2, 1e-7)?
        .face_result()?
        .as_shape()
        .clone();
    // the sphere's face is oriented outward: toward the center is a negative distance
    thicken_by_arc(&sheet, -RADIUS)
}

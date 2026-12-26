//! A 10 by 8 rectangle in the plane z = 0, a single flat face, thickened by 2 to its +z side.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{HSurface, Plane, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::sync::Arc;

const SIZE: (f64, f64) = (10.0, 8.0);
const THICKNESS: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    // the plane z = 0, its normal +z, bounded in its own (u, v) = (x, y)
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::default())));
    let sheet = MakeFace::surface_bounds(&plane, 0.0, SIZE.0, 0.0, SIZE.1, 1e-7)?.face_result()?.clone();
    thicken(sheet.as_shape(), THICKNESS)
}

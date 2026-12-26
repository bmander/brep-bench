//! The trough z = x^2/8 for -4 <= x <= 4 and 0 <= y <= 10, a B-spline surface of degree 2 by 1, thickened
//! by 1 toward the parabola's focus.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::Pnt;
use occt_topo::Shape;
use std::sync::Arc;

/// (x, z) of the control points in u
const SECTION: [(f64, f64); 3] = [(-4.0, 2.0), (0.0, -2.0), (4.0, 2.0)];
/// y of the control points in v
const YS: [f64; 2] = [0.0, 10.0];
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = SECTION.iter().flat_map(|&(x, z)| YS.iter().map(move |&y| Pnt::new(x, y, z))).collect();
    let surface = BSplineSurface::new(&poles, YS.len(), &[0.0, 1.0], &[0.0, 1.0], &[3, 3], &[2, 2], 2, 1, false, false)?;
    // dS/du x dS/dv is +z at the vertex: the normal points to the concave side
    let surface: HSurface = Arc::new(Surface::BSpline(surface));
    let sheet = MakeFace::surface(&surface, 1e-9)?.face_result()?.clone();
    thicken(sheet.as_shape(), THICKNESS)
}

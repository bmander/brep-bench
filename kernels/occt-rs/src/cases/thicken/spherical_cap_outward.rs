//! The cap of the sphere of `radius` about the origin within `half_angle` (degrees) of the z axis,
//! thickened by `thickness` away from the sphere's centre. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`thicken/spherical-cap`: cos a = 3/5).

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{HSurface, SphericalSurface, Surface};
use occt_gp::Ax3;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let radius = param_f64("radius", 10.0);
    let thickness = param_f64("thickness", 2.0);
    let alpha = param_f64("half_angle", (0.6_f64).acos().to_degrees()).to_radians();
    // latitude v from the rim, `half_angle` from the pole, to the pole
    let sphere: HSurface = Arc::new(Surface::Sphere(SphericalSurface::new(Ax3::default(), radius)?));
    let sheet = MakeFace::surface_bounds(&sphere, 0.0, TAU, FRAC_PI_2 - alpha, FRAC_PI_2, 1e-7)?.face_result()?.clone();
    thicken(sheet.as_shape(), thickness)
}

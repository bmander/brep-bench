//! A catenoid sheet thickened half a unit along both normals.

use crate::helpers::*;
use crate::Refusal;
use occt_approx::points_to_bspline::{approximate_with_parameters, curve3d, Shape as ApproxShape};
use occt_brepbuilder::MakeEdge;
use occt_geom::{Curve, HCurve};
use occt_gp::gp;
use occt_topo::Shape;
use std::f64::consts::TAU;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    // Fit only the supplied catenary. Both offset curves are made by the kernel.
    let mut points = Vec::with_capacity(65);
    let mut params = Vec::with_capacity(65);
    for i in 0..65 {
        let u = i as f64 / 32.0 - 1.0;
        points.push([4.0 * u.cosh(), 0.0, 4.0 * u]);
        params.push(u);
    }
    let fitted = approximate_with_parameters(&points, &params, 8, 12, ApproxShape::C2, 1e-10)
        .map_err(|e| Refusal(e.to_string()))?
        .ok_or_else(|| Refusal("could not fit the catenary".into()))?;
    let mid: HCurve = Arc::new(Curve::BSpline(curve3d(&fitted).map_err(|e| Refusal(e.to_string()))?));

    // The catenoid sheet, thickened by the kernel half a unit to each side.
    let sheet = revolve(MakeEdge::curve(&mid)?.edge()?.as_shape(), gp::OZ, TAU)?;
    thicken_both_sides(&sheet, 0.5, 0.5)
}

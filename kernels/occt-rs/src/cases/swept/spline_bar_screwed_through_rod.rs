//! A rod threaded by a bar whose section is a spline.

use crate::helpers::{cylinder_z, extrude};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, Plane, Surface};
use occt_gp::{Ax1, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::sync::Arc;

pub(crate) const SECTION: [(f64, f64); 7] = [
    (3.5, 0.0),
    (4.5, -1.5),
    (8.0, -1.5),
    (12.0, -1.0),
    (12.0, 1.0),
    (8.0, 1.5),
    (4.5, 1.5),
];

/// The case at `scale` times its size.
pub(crate) fn build_scaled(scale: f64) -> Result<Shape, Refusal> {
    let half = 8.0 * scale;
    let poles: Vec<Pnt> = SECTION
        .iter()
        .map(|&(x, z)| Pnt::new(x * scale, -half, z * scale))
        .collect();
    let knots: Vec<f64> = (0..=poles.len()).map(|i| i as f64).collect();
    let mults = vec![1i32; poles.len() + 1];
    let curve = Arc::new(Curve::BSpline(BSplineCurve::new(
        poles, knots, mults, 3, true,
    )?));
    let edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(
        Pnt::new(0.0, -half, 0.0),
        Dir::new(0.0, 1.0, 0.0)?,
    )));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    let bar = extrude(face.as_shape(), Vec3::new(0.0, 2.0 * half, 0.0))?;
    let rod = cylinder_z(5.0 * scale, 20.0 * scale)?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &rod,
        &bar,
        &Motion::screw(axis, 6.0 * scale),
        (-90f64).to_radians(),
        1350f64.to_radians(),
    )?)
}

pub fn build() -> Result<Shape, Refusal> {
    build_scaled(1.0)
}

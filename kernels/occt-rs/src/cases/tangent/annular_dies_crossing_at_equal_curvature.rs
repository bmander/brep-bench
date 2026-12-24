//! Unite two annular dies tangent to second order along their crossing circle.

use crate::helpers::*;
use crate::sweep::outward;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BezierCurve, Curve, GeomCurve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::TAU;
use std::sync::Arc;

fn die(sign: f64) -> Result<Shape, Refusal> {
    // The given polynomials in the degree-five Bernstein basis on [-1,1].
    let radii = [16.0 / 5.0, 16.0 / 5.0, 4.0, 4.0, 24.0 / 5.0, 24.0 / 5.0];
    let offsets = [-10.0, 2.0, 2.0, -2.0, -2.0, 10.0];
    let poles: Vec<Pnt> = radii
        .iter()
        .zip(offsets)
        .map(|(&r, dz)| Pnt::new(r, 0.0, 2.0 + sign * dz / 15.0))
        .collect();
    let curve: HCurve = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    // The two roofs have third-order contact. Put a vertex on each
    // meridian at t=0 so the intersection is already an edge of both dies.
    let mut edges = Vec::new();
    for (lo, hi) in [(0.0, 0.5), (0.5, 1.0)] {
        edges.push(MakeEdge::curve_params(&curve, lo, hi)?.edge()?.clone());
    }
    let corners = [
        curve.value(1.0)?,
        Pnt::new(24.0 / 5.0, 0.0, 0.0),
        Pnt::new(16.0 / 5.0, 0.0, 0.0),
        curve.value(0.0)?,
    ];
    for w in corners.windows(2) {
        edges.push(MakeEdge::from_points(&w[0], &w[1])?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let xz: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&xz, &wire, true)?.face_result()?.clone();
    outward(&revolve(face.as_shape(), gp::OZ, TAU)?)
}

pub fn build() -> Result<Shape, Refusal> {
    fuse(&die(-1.0)?, &die(1.0)?)
}

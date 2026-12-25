//! Intersect parabolic barrel vaults. Each quadratic Bezier runs from height 2 to 5 to 2.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BezierCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax3, Pnt, Vec3, D};
use occt_topo::Shape;
use std::sync::Arc;

fn vault(across: bool) -> Result<Shape, Refusal> {
    let point = |x: f64, z: f64| {
        if across {
            Pnt::new(-4.0, x, z)
        } else {
            Pnt::new(x, -4.0, z)
        }
    };
    let roof: HCurve = Arc::new(Curve::Bezier(BezierCurve::new(vec![
        point(-3.0, 2.0),
        point(0.0, 8.0),
        point(3.0, 2.0),
    ])?));
    let mut edges = vec![MakeEdge::curve(&roof)?.edge()?.clone()];
    let corners = [point(3.0, 2.0), point(3.0, 0.0), point(-3.0, 0.0), point(-3.0, 2.0)];
    for w in corners.windows(2) {
        edges.push(MakeEdge::from_points(&w[0], &w[1])?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let (normal, xdir) = if across { (D::X, D::Y) } else { (D::Y, D::X) };
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        point(0.0, 0.0),
        normal,
        xdir,
    ))));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let v = if across { Vec3::new(8.0, 0.0, 0.0) } else { Vec3::new(0.0, 8.0, 0.0) };
    crate::sweep::outward(&extrude(face.as_shape(), v)?)
}

pub fn build() -> Result<Shape, Refusal> {
    common(&vault(false)?, &vault(true)?)
        .map_err(|_| Refusal("the common of the two roofs failed at their shared crown".into()))
}

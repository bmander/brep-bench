//! Extrude the exact polynomial blend profile along the whole upright edge.

use crate::helpers::*;
use crate::sweep::outward;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BezierCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax3, Pnt, Vec3, D};
use occt_topo::Shape;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    // The placed (X,Y) polynomials in degree-seven Bernstein form, times 35.
    let xy = [
        (284.0, 0.0),
        (299.0, 0.0),
        (314.0, 0.0),
        (329.0, 6.0),
        (344.0, 21.0),
        (350.0, 45.0),
        (350.0, 75.0),
        (350.0, 105.0),
    ];
    let poles: Vec<Pnt> = xy.iter().map(|&(x, y)| Pnt::new(x / 35.0, y / 35.0, 0.0)).collect();
    let (start, end) = (poles[0], poles[7]);
    let arc: HCurve = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    let mut edges = vec![MakeEdge::curve(&arc)?.edge()?.clone()];
    let rest = [end, Pnt::new(10.0, 8.0, 0.0), Pnt::new(0.0, 8.0, 0.0), Pnt::new(0.0, 0.0, 0.0), start];
    for w in rest.windows(2) {
        edges.push(MakeEdge::from_points(&w[0], &w[1])?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let xy_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::Z,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&xy_plane, &wire, true)?.face_result()?.clone();
    outward(&extrude(face.as_shape(), Vec3::new(0.0, 0.0, 6.0))?)
}

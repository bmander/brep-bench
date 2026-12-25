//! The cube of side 10, its edge where the faces x = 10 and y = 10 meet chamfered with a distance on
//! the face x = 10 growing linearly along the edge, 1 at z = 0 to 3 at z = 10, and 2 on the face
//! y = 10.
//!
//! MakeChamfer::add_variable builds it with straight sections square to the edge: the chamfer is
//! the hyperbolic paraboloid ruled by them.

use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeChamfer;
use occt_geom::Surface;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const SIDE: f64 = 10.0;
const D1_BOTTOM: f64 = 1.0;
const D1_TOP: f64 = 3.0;
const D2: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let tol = 1e-9 * SIDE;
    let on_x = |e: &occt_topo::Edge| edge_midpoint(e).is_some_and(|q| (q.x() - SIDE).abs() <= tol);
    let edge = all_edges(&cube)
        .into_iter()
        .find(|e| on_x(e) && edge_midpoint(e).is_some_and(|q| (q.y() - SIDE).abs() <= tol))
        .ok_or("no edge where x = 10 meets y = 10")?;
    let face_x = all_faces(&cube)
        .into_iter()
        .filter(|f| matches!(bt::surface(f).0.as_deref(), Some(Surface::Plane(_))))
        .find(|f| {
            let edges = all_edges(f.as_shape());
            edges.iter().any(|e| e.as_shape().is_same(edge.as_shape())) && edges.iter().all(on_x)
        })
        .ok_or("no face x = 10 along the edge")?;
    // The law runs from the edge's natural first vertex.
    let (v1, _) = top_exp::vertices(&edge, false);
    let law_x = if bt::pnt(&v1).z() < 0.5 * SIDE {
        (D1_BOTTOM, D1_TOP)
    } else {
        (D1_TOP, D1_BOTTOM)
    };
    let mut chamfer = MakeChamfer::new(cube);
    chamfer.add_variable(law_x, (D2, D2), &edge, &face_x);
    chamfer.build();
    if !chamfer.is_done() {
        return Err(format!(
            "MakeChamfer could not chamfer the edge: {:?}",
            chamfer.last_error()
        )
        .into());
    }
    Ok(chamfer.shape()?.clone())
}

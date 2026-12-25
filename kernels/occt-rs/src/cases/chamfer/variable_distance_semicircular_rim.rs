//! The half cylinder of radius 5 on the z axis from z = 0 to 6, on the side x ≥ 0, its top's half
//! circle chamfered by the same distance on both faces, growing linearly with the angle round the
//! z axis: 1 where the edge starts at (0, −5, 6), 2 where it ends at (0, 5, 6).
//!
//! MakeChamfer::add_variable builds it with straight sections: ruled between the spiral on the top
//! and the helix down the side, each ruling in its half plane through the axis.

use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeChamfer;
use occt_geom::Surface;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};
use std::f64::consts::PI;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 6.0;
const D_START: f64 = 1.0;
const D_END: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let frame = Ax2::new(Pnt::new(0.0, 0.0, 0.0), gp::DZ, Dir::new(0.0, -1.0, 0.0)?)?;
    let solid = MakeOneAxis::cylinder_axes_angle(frame, RADIUS, HEIGHT, PI)?
        .solid()?
        .into_shape();
    let tol = 1e-9 * RADIUS;
    let rim = all_edges(&solid)
        .into_iter()
        .filter(|e| !bt::degenerated(e))
        .find(|e| {
            edge_midpoint(e).is_some_and(|q| {
                (q.z() - HEIGHT).abs() <= tol && (q.x().hypot(q.y()) - RADIUS).abs() <= tol
            })
        })
        .ok_or("no half circle on the top")?;
    let top = all_faces(&solid)
        .into_iter()
        .filter(|f| matches!(bt::surface(f).0.as_deref(), Some(Surface::Plane(_))))
        .find(|f| {
            all_edges(f.as_shape())
                .iter()
                .any(|e| e.as_shape().is_same(rim.as_shape()))
        })
        .ok_or("no top face along the rim")?;
    // The law runs from the edge's natural first vertex.
    let (v1, _) = top_exp::vertices(&rim, false);
    let law = if bt::pnt(&v1).y() < 0.0 {
        (D_START, D_END)
    } else {
        (D_END, D_START)
    };
    let mut chamfer = MakeChamfer::new(solid);
    chamfer.add_variable(law, law, &rim, &top);
    chamfer.build();
    if !chamfer.is_done() {
        return Err(format!(
            "MakeChamfer could not chamfer the rim: {:?}",
            chamfer.last_error()
        )
        .into());
    }
    Ok(chamfer.shape()?.clone())
}

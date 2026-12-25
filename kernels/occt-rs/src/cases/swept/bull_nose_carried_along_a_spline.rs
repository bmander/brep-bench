//! A leaning bull-nose mill carried along a spline.
//!
//! The frame that rides the curve turns the mill as the curve turns, so the motion's twist
//! changes as it runs: occt-solidsweep's general route, with the path motion that follows the
//! curve (its x axis the tangent, its z axis up).

use crate::helpers::{box_corners, cylinder, edges_where, fillet_edges};
use crate::Refusal;
use occt_geom::{BezierCurve, Curve, HCurve};
use occt_gp::{Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut_general, PathMotion, PathOrientation};
use occt_topo::Shape;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = [(0.0, 0.0), (10.0, 0.0), (20.0, 20.0), (30.0, 20.0)]
        .iter()
        .map(|&(x, y)| Pnt::new(x, y, 0.0))
        .collect();
    let curve: HCurve = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    let lean = 30f64.to_radians();
    let a = (lean.sin(), 0.0, lean.cos());
    let c = Pnt::new(0.0, 0.0, -1.0);
    let drum = cylinder(Ax2::from_pnt_dir(c, Dir::new(a.0, a.1, a.2)?), 2.0, 3.0)?;
    // the end's rim: the circle of radius 2 about c, square to the axis
    let rim = edges_where(&drum, |m| {
        let d = (m.x() - c.x(), m.y() - c.y(), m.z() - c.z());
        let along = d.0 * a.0 + d.1 * a.1 + d.2 * a.2;
        along.abs() < 1e-6 && ((d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt() - 2.0).abs() < 1e-6
    });
    if rim.len() != 1 {
        return Err(Refusal(format!("found {} end rims on the mill", rim.len())));
    }
    let mill = fillet_edges(&drum, &rim, 0.5)?;
    let block = box_corners(Pnt::new(-6.0, -6.0, -8.0), Pnt::new(36.0, 26.0, 0.0))?;
    let motion = PathMotion::new(
        curve,
        PathOrientation::Follow {
            up: Dir::new(0.0, 0.0, 1.0)?,
        },
    );
    Ok(sweep_cut_general(&block, &mill, &motion, 0.0, 1.0)?)
}

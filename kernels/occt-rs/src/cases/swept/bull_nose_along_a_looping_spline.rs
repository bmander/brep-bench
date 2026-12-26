//! A groove that crosses itself: a bull-nose mill run round a looping spline.
//!
//! The mill is round about its own upright axis, so the frame it rides in only carries it:
//! occt-solidsweep's general route with the path motion of fixed orientation. That route refuses
//! it honestly: the mill's flat end slides within itself (a face with no characteristic curve,
//! which the general route does not sweep yet), and where the curve turns tighter than the mill
//! the envelope folds through itself (which it detects, and does not trim yet).

use crate::helpers::{box_corners, cylinder, edges_where, fillet_edges};
use crate::Refusal;
use occt_geom::{BezierCurve, Curve, HCurve};
use occt_gp::{Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut_general, PathMotion, PathOrientation};
use occt_topo::Shape;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = [(0.0, 0.0), (30.0, 20.0), (-10.0, 20.0), (20.0, 0.0)]
        .iter()
        .map(|&(x, y)| Pnt::new(x, y, 0.0))
        .collect();
    let curve: HCurve = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    // upright, its foot 1.5 below the block's top, up to 5 above it
    let c = Pnt::new(0.0, 0.0, -1.5);
    let drum = cylinder(Ax2::from_pnt_dir(c, Dir::new(0.0, 0.0, 1.0)?), 2.0, 6.5)?;
    let rim = edges_where(&drum, |m| {
        (m.z() - c.z()).abs() < 1e-6 && ((m.x() - c.x()).hypot(m.y() - c.y()) - 2.0).abs() < 1e-6
    });
    if rim.len() != 1 {
        return Err(Refusal(format!("found {} end rims on the mill", rim.len())));
    }
    let mill = fillet_edges(&drum, &rim, 0.5)?;
    let block = box_corners(Pnt::new(-10.0, -10.0, -8.0), Pnt::new(30.0, 25.0, 0.0))?;
    let motion = PathMotion::new(curve, PathOrientation::Fixed);
    Ok(sweep_cut_general(&block, &mill, &motion, 0.0, 1.0)?)
}

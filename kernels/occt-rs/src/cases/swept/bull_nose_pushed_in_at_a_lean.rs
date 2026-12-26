//! A bull-nose mill pushed straight down into a block at a lean.

use crate::helpers::{box_corners, cylinder, edges_where, fillet_edges};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lean = 30f64.to_radians();
    let a = (lean.sin(), 0.0, lean.cos());
    let c = Pnt::new(0.0, 0.0, 4.0);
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
    let block = box_corners(Pnt::new(-8.0, -8.0, -8.0), Pnt::new(8.0, 8.0, 0.0))?;
    Ok(sweep_cut(
        &block,
        &mill,
        &Motion::slide(Vec3::new(0.0, 0.0, -8.0)),
        0.0,
        1.0,
    )?)
}

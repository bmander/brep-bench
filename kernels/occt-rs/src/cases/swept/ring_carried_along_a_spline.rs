//! A wheel carried along a spline, cutting with its rim.
//!
//! The frame that rides the curve turns the ring as the curve turns: occt-solidsweep's general
//! route, with the path motion that follows the curve (its x axis the tangent, its z axis up).

use crate::helpers::{box_corners, torus};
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
    let ring = torus(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.5), Dir::new(0.0, 1.0, 0.0)?),
        1.5,
        0.5,
    )?;
    let block = box_corners(Pnt::new(-6.0, -6.0, -8.0), Pnt::new(36.0, 26.0, 0.0))?;
    let motion = PathMotion::new(
        curve,
        PathOrientation::Follow {
            up: Dir::new(0.0, 0.0, 1.0)?,
        },
    );
    Ok(sweep_cut_general(&block, &ring, &motion, 0.0, 1.0)?)
}

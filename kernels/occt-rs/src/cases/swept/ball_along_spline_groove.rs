//! A groove carried along a spline by a ball.

use crate::helpers::{box_corners, sphere};
use crate::Refusal;
use occt_geom::{BezierCurve, Curve};
use occt_gp::Pnt;
use occt_solidsweep::{sweep_cut_general, PathMotion, PathOrientation};
use occt_topo::Shape;
use std::sync::Arc;

const CONTROL: [(f64, f64, f64); 4] = [
    (0.0, 0.0, 0.0),
    (10.0, 0.0, 0.0),
    (20.0, 20.0, 0.0),
    (30.0, 20.0, 0.0),
];
const BALL_RADIUS: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = CONTROL.iter().map(|&(x, y, z)| Pnt::new(x, y, z)).collect();
    let bezier = BezierCurve::new(poles)?;
    // The ball's centre rides the curve over its whole parameter range [0, 1]; the ball is only
    // carried, not turned.
    let motion = PathMotion::new(Arc::new(Curve::Bezier(bezier)), PathOrientation::Fixed);
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), BALL_RADIUS)?;
    let block = box_corners(Pnt::new(-6.0, -6.0, -8.0), Pnt::new(36.0, 26.0, 0.0))?;
    Ok(sweep_cut_general(&block, &ball, &motion, 0.0, 1.0)?)
}

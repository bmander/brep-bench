//! A hole bored by a drill pushed along its own axis.

use crate::helpers::{box_corners, polygon_face, revolve};
use crate::Refusal;
use occt_gp::{Ax1, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

const AXIS_X: f64 = 10.0;
const AXIS_Y: f64 = 0.0;
const POINT: f64 = 6.0;
const TOP: f64 = 14.0;
const RADIUS: f64 = 2.0;
const HALF_ANGLE_DEG: f64 = 59.0;

pub fn build() -> Result<Shape, Refusal> {
    let shoulder = POINT + RADIUS / HALF_ANGLE_DEG.to_radians().tan();
    let profile = [
        Pnt::new(AXIS_X, AXIS_Y, POINT),
        Pnt::new(AXIS_X + RADIUS, AXIS_Y, shoulder),
        Pnt::new(AXIS_X + RADIUS, AXIS_Y, TOP),
        Pnt::new(AXIS_X, AXIS_Y, TOP),
    ];
    let half = polygon_face(&profile)?;
    let drill = revolve(
        half.as_shape(),
        Ax1::from_pnt_d(Pnt::new(AXIS_X, AXIS_Y, 0.0), D::Z),
        2.0 * PI,
    )?;
    let push: (f64, f64, f64) = (0.0, 0.0, -20.0);
    let motion = Motion::slide(Vec3::new(push.0, push.1, push.2));
    let plate = box_corners(Pnt::new(0.0, -5.0, 0.0), Pnt::new(20.0, 5.0, 4.0))?;
    Ok(sweep_cut(&plate, &drill, &motion, 0.0, 1.0)?)
}

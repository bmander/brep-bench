//! A pointed drill swung partway into a curved block.

use crate::helpers::{polygon_face, revolve};
use crate::sweep::{ring_sector, turn};
use crate::Refusal;
use occt_gp::{Ax1, Pnt, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

const AXIS: f64 = 10.0;
const POINT: f64 = -0.8;
const TOP: f64 = 3.0;
const RADIUS: f64 = 1.0;
const HALF_ANGLE_DEG: f64 = 59.0;
const START: f64 = -140.0;
const STOP: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let shoulder = POINT + RADIUS / HALF_ANGLE_DEG.to_radians().tan();
    let profile = [
        Pnt::new(AXIS, 0.0, POINT),
        Pnt::new(AXIS + RADIUS, 0.0, shoulder),
        Pnt::new(AXIS + RADIUS, 0.0, TOP),
        Pnt::new(AXIS, 0.0, TOP),
    ];
    let half = polygon_face(&profile)?;
    let drill = revolve(
        half.as_shape(),
        Ax1::from_pnt_d(Pnt::new(AXIS, 0.0, 0.0), D::Z),
        2.0 * PI,
    )?;
    let oz = Ax1::from_d(D::Z);
    let tool = turn(&drill, oz, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &tool,
        &Motion::turn(oz),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

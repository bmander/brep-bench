//! A half drum swung partway into a curved block, its arcs ending at its cut.

use crate::sweep::{ring_sector, turn};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, D};
use occt_prim::api::MakeOneAxis;
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

const AXIS: f64 = 10.0;
const RADIUS: f64 = 1.0;
const LOW: f64 = -0.5;
const HIGH: f64 = 0.5;
const START: f64 = -140.0;
const STOP: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let half = MakeOneAxis::cylinder_axes_angle(
        Ax2::from_pnt_d_d(Pnt::new(AXIS, 0.0, LOW), D::Z, D::NX),
        RADIUS,
        HIGH - LOW,
        PI,
    )?
    .solid()?
    .into_shape();
    let tool = turn(&half, gp::OZ, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &tool,
        &Motion::turn(gp::OZ),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

//! A slot swung by a pin lying along a radius.

use crate::helpers::cylinder;
use crate::sweep::{ring_sector, turn};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const RADIUS: f64 = 0.5;
const NEAR: f64 = 6.0;
const FAR: f64 = 11.0;
const START: f64 = -140.0;
const STOP: f64 = 140.0;

pub fn build() -> Result<Shape, Refusal> {
    let pin = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(NEAR, 0.0, 0.0), D::X, D::Y),
        RADIUS,
        FAR - NEAR,
    )?;
    let tool = turn(&pin, gp::OZ, START)?;
    let block = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    Ok(sweep_cut(
        &block,
        &tool,
        &Motion::turn(gp::OZ),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

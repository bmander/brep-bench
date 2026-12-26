//! A helical groove milled by a tapered cutter screwed across a ring sector.

use crate::helpers::cone;
use crate::sweep::{ring_sector, screw};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const AXIS: f64 = 10.0;
const LOW: f64 = -0.6;
const HIGH: f64 = 1.4;
const LOW_RADIUS: f64 = 0.4;
const HIGH_RADIUS: f64 = 1.0;
const LEAD: f64 = 2.0;
const START: f64 = -140.0;
const STOP: f64 = 140.0;

pub fn build() -> Result<Shape, Refusal> {
    let frustum = cone(
        Ax2::from_pnt_d(Pnt::new(AXIS, 0.0, LOW), D::Z),
        LOW_RADIUS,
        HIGH_RADIUS,
        HIGH - LOW,
    )?;
    let tool = screw(&frustum, LEAD, START)?;
    let block = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    Ok(sweep_cut(
        &block,
        &tool,
        &Motion::screw(gp::OZ, LEAD),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

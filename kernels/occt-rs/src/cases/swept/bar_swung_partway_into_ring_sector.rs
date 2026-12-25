//! A small bar swung partway into a curved block.

use crate::helpers::box_corners;
use crate::sweep::{ring_sector, turn};
use crate::Refusal;
use occt_gp::{Ax1, Pnt, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const START: f64 = -140.0;
const STOP: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let oz = Ax1::from_d(D::Z);
    let raw = box_corners(Pnt::new(10.0, -0.5, -0.6), Pnt::new(11.0, 0.5, 0.6))?;
    let bar = turn(&raw, oz, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &bar,
        &Motion::turn(oz),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

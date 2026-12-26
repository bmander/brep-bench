//! A ring lying flat, swung partway into a curved block.

use crate::helpers::torus;
use crate::sweep::{ring_sector, turn};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Pnt, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const CENTRE: (f64, f64, f64) = (10.0, 0.0, 0.0);
const RING: f64 = 1.0;
const TUBE: f64 = 0.4;
const START: f64 = -140.0;
const STOP: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let centre_pnt = Pnt::new(CENTRE.0, CENTRE.1, CENTRE.2);
    let ring = torus(Ax2::from_pnt_d(centre_pnt, D::Z), RING, TUBE)?;
    let oz = Ax1::from_d(D::Z);
    let tool = turn(&ring, oz, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &tool,
        &Motion::turn(oz),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

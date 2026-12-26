//! A ring lying flat, turned a whole turn about a line beside it.

use crate::helpers::torus;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, D};
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::Shape;
use std::f64::consts::TAU;

const CENTRE_R: f64 = 8.0;
const RING: f64 = 3.0;
const TUBE: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let ring = torus(
        Ax2::from_pnt_d(Pnt::new(CENTRE_R, 0.0, 0.0), D::Z),
        RING,
        TUBE,
    )?;
    Ok(sweep_solid(&ring, &Motion::turn(gp::OZ), 0.0, TAU)?)
}

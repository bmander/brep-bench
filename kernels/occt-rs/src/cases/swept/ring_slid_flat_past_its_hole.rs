//! A ring lying flat, slid across farther than its hole.

use crate::helpers::torus;
use crate::Refusal;
use occt_gp::{gp, Vec3};
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::Shape;

const RING: f64 = 6.0;
const TUBE: f64 = 2.0;
const SLIDE: (f64, f64, f64) = (15.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let ring = torus(gp::XOY, RING, TUBE)?;
    Ok(sweep_solid(
        &ring,
        &Motion::slide(Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2)),
        0.0,
        1.0,
    )?)
}

//! A V bit engraving a line that stops inside a block.

use crate::helpers::{box_corners, cone};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const POINT: (f64, f64, f64) = (5.0, 0.0, -2.0);
const TOP: f64 = 3.0;
const HALF_ANGLE: f64 = 45.0;
const SLIDE: (f64, f64, f64) = (15.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let height = TOP - POINT.2;
    let bit = cone(
        Ax2::from_pnt_d_d(Pnt::new(POINT.0, POINT.1, POINT.2), D::Z, D::X),
        0.0,
        height * HALF_ANGLE.to_radians().tan(),
        height,
    )?;
    let block = box_corners(Pnt::new(0.0, -10.0, -10.0), Pnt::new(30.0, 10.0, 0.0))?;
    Ok(sweep_cut(
        &block,
        &bit,
        &Motion::slide(Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2)),
        0.0,
        1.0,
    )?)
}

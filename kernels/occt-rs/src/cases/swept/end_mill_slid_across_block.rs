//! A slot cut by an end mill slid across a block.

use crate::helpers::{box_corners, cylinder};
use crate::sweep::slid;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const MILL_FOOT: (f64, f64, f64) = (-5.0, 0.0, 7.0);
const RADIUS: f64 = 2.0;
const HEIGHT: f64 = 8.0;
const SLIDE: (f64, f64, f64) = (30.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let mill = cylinder(
        Ax2::from_pnt_d(Pnt::new(MILL_FOOT.0, MILL_FOOT.1, MILL_FOOT.2), D::Z),
        RADIUS,
        HEIGHT,
    )?;
    let block = box_corners(Pnt::new(0.0, -5.0, 0.0), Pnt::new(20.0, 5.0, 10.0))?;
    Ok(sweep_cut(
        &block,
        &mill,
        &Motion::slide(Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2)),
        0.0,
        1.0,
    )?)
}

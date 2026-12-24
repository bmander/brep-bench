//! Six overlapping holes cut one after another round a disk; the last frees its core, and the
//! solid is both pieces.

use crate::helpers::{cut, cylinder};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const DISK: f64 = 30.0;
const THICKNESS: f64 = 5.0;
const HOLE: f64 = 10.0;
const PITCH: f64 = 16.0;
const COUNT: usize = 6;

pub fn build() -> Result<Shape, Refusal> {
    let mut disk = cylinder(Ax2::from_pnt_d(Pnt::new(0.0, 0.0, 0.0), D::Z), DISK, THICKNESS)?;
    for k in 0..COUNT {
        let a = (k as f64 * 360.0 / COUNT as f64).to_radians();
        let at = Pnt::new(PITCH * a.cos(), PITCH * a.sin(), -1.0);
        let hole = cylinder(Ax2::from_pnt_d(at, D::Z), HOLE, THICKNESS + 2.0)?;
        disk = cut(&disk, &hole)?;
    }
    Ok(disk)
}

//! A disk of radius 10 and height 6 bored through by radius 4 about (4, 0), its bore wall moved along +x by
//! 2 + (2 breakout - 1) step: toward the rim, or out through it.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::api::move_cavity_wall;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let disk = drilled(&cyl_z((0.0, 0.0, 0.0), 10.0, 6.0)?, 4.0, 0.0, 4.0, -1.0, 7.0)?;
    let wall = face_through(&disk, Pnt::new(4.0, 4.0, 3.0))?;
    let shift = 2.0 + (2.0 * param_f64("breakout", 1.0) - 1.0) * param_f64("step", 1.0);
    move_cavity_wall(&disk, &wall, &Vec3::new(shift, 0.0, 0.0)).map_err(|e| Refusal(format!("move_cavity_wall: {e}")))
}

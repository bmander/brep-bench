//! A quarter ring swept a turn and a half by a screw of unit rise per radian.

use crate::sweep::{ring_sector, screwed_opts, united};
use crate::Refusal;
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    // The top and forward radial end lead. A span shorter than 270 degrees
    // cannot reenter the same angular sector, so these faces can travel together.
    let sector = ring_sector(2.0, 5.0, 0.0, 5.0, 0.0, 90.0)?;
    united(&screwed_opts(&sector, 2.0 * PI, 0.0, 540.0, &[], Some(180.0), true)?)
}

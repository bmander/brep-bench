//! A drum plunged aslant into a plate, stopping inside.

use crate::helpers::{box_corners, cylinder};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const DRUM_START: (f64, f64, f64) = (6.0, 0.0, -5.0);
const DRUM_RADIUS: f64 = 2.0;
const DRUM_LENGTH: f64 = 8.0;
const LEAN: f64 = 0.3;
const PUSH: f64 = 8.0;

pub fn build() -> Result<Shape, Refusal> {
    let drum = cylinder(
        Ax2::from_pnt_d(Pnt::new(DRUM_START.0, DRUM_START.1, DRUM_START.2), D::X),
        DRUM_RADIUS,
        DRUM_LENGTH,
    )?;
    let push = (PUSH * LEAN, 0.0, PUSH * (1.0 - LEAN * LEAN).sqrt());
    let plate = box_corners(Pnt::new(0.0, -5.0, 0.0), Pnt::new(20.0, 5.0, 4.0))?;
    Ok(sweep_cut(
        &plate,
        &drum,
        &Motion::slide(Vec3::new(push.0, push.1, push.2)),
        0.0,
        1.0,
    )?)
}

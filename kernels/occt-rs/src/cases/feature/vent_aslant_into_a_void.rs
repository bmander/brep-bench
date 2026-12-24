//! A vent drilled aslant from the top of a block into a sealed ball-shaped void, and no further.
//!
//! The hole starts at the void's center (inside the ball, so its start face is in empty space)
//! and runs out past the top: the cut opens the void without touching its far side.

use crate::helpers::{box_corners, cut, cylinder, sphere};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const HALF: f64 = 20.0;
const VOID: f64 = 13.0;
const VENT: f64 = 5.0;
const LEAN_DEG: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-HALF, -HALF, -HALF), Pnt::new(HALF, HALF, HALF))?;
    let hollow = cut(&block, &sphere(Pnt::new(0.0, 0.0, 0.0), VOID)?)?;
    let (s, c) = LEAN_DEG.to_radians().sin_cos();
    let axis = Dir::new(s, 0.0, c)?;
    // Long enough for the whole rim of its far end to clear the top face.
    let length = (HALF + VENT * s) / c + VENT;
    let vent = cylinder(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), axis), VENT, length)?;
    cut(&hollow, &vent)
}

//! A stepped block drilled through at 30° by a hole whose mouth lies across the step.

use crate::helpers::{cut, cylinder, extrude, polygon_face};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;

const SECTION: [(f64, f64); 6] = [
    (0.0, 0.0),
    (40.0, 0.0),
    (40.0, 10.0),
    (20.0, 10.0),
    (20.0, 20.0),
    (0.0, 20.0),
];
const DEPTH: f64 = 30.0;
const THROUGH: (f64, f64, f64) = (20.0, 15.0, 14.0);
const RADIUS: f64 = 5.0;
const LEAN_DEG: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = SECTION.iter().map(|&(x, z)| Pnt::new(x, 0.0, z)).collect();
    let block = extrude(polygon_face(&pts)?.as_shape(), Vec3::new(0.0, DEPTH, 0.0))?;

    let (s, c) = LEAN_DEG.to_radians().sin_cos();
    let (px, py, pz) = THROUGH;
    let top = SECTION.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    // From below the floor to above the upper tread, with room for the tilted rim at each end.
    let below = (pz + RADIUS * s) / c + RADIUS;
    let above = (top - pz + RADIUS * s) / c + RADIUS;
    let start = Pnt::new(px - below * s, py, pz - below * c);
    let hole = cylinder(Ax2::from_pnt_dir(start, Dir::new(s, 0.0, c)?), RADIUS, below + above)?;
    cut(&block, &hole)
}

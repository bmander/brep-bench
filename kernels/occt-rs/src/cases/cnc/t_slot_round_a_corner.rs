//! A T-slot milled round a square corner: the plate less everything an upright T-slot mill passes
//! through as its tip slides along two straight moves.

use crate::helpers::{box_corners, cylinder, fuse};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const PLATE: ((f64, f64, f64), (f64, f64, f64)) = ((0.0, 0.0, -20.0), (100.0, 80.0, 0.0));
const HEAD_RADIUS: f64 = 8.0;
const HEAD_HEIGHT: f64 = 5.0;
const NECK_RADIUS: f64 = 4.0;
const NECK_TOP: f64 = 30.0;
/// The tip's positions, in order; each move between them is a straight slide.
const PATH: [(f64, f64, f64); 3] = [
    (-15.0, 50.0, -12.0),
    (60.0, 50.0, -12.0),
    (60.0, -15.0, -12.0),
];

fn mill(tip: (f64, f64, f64)) -> Result<Shape, Refusal> {
    let (x, y, z) = tip;
    let head = cylinder(
        Ax2::from_pnt_d(Pnt::new(x, y, z), D::Z),
        HEAD_RADIUS,
        HEAD_HEIGHT,
    )?;
    let neck = cylinder(
        Ax2::from_pnt_d(Pnt::new(x, y, z + HEAD_HEIGHT), D::Z),
        NECK_RADIUS,
        NECK_TOP - HEAD_HEIGHT,
    )?;
    fuse(&head, &neck)
}

pub fn build() -> Result<Shape, Refusal> {
    let ((x0, y0, z0), (x1, y1, z1)) = PLATE;
    let mut part = box_corners(Pnt::new(x0, y0, z0), Pnt::new(x1, y1, z1))?;
    for w in PATH.windows(2) {
        let (from, to) = (w[0], w[1]);
        let v = Vec3::new(to.0 - from.0, to.1 - from.1, to.2 - from.2);
        part = sweep_cut(&part, &mill(from)?, &Motion::slide(v), 0.0, 1.0)?;
    }
    Ok(part)
}

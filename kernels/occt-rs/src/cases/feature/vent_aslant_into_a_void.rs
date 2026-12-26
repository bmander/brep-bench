//! A vent drilled aslant from the top of a block into a sealed ball-shaped void, and no further.
//!
//! A prism feature (BRepFeat_MakePrism) cut from the block's top face until the void's sphere, the disk of the
//! vent drawn on the plane square to its axis through the void's center.

use crate::helpers::{box_corners, circle_face, cut, face_through, prism_from_to, sphere};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const HALF: f64 = 20.0;
const VOID: f64 = 13.0;
const VENT: f64 = 5.0;
const LEAN_DEG: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-HALF, -HALF, -HALF), Pnt::new(HALF, HALF, HALF))?;
    let center = Pnt::new(0.0, 0.0, 0.0);
    let hollow = cut(&block, &sphere(center, VOID)?)?;
    let (s, c) = LEAN_DEG.to_radians().sin_cos();
    let axis = Dir::new(s, 0.0, c)?;
    let top = face_through(&hollow, Pnt::new(HALF * s / c, 0.0, HALF))?;
    let ball = face_through(&hollow, Pnt::new(VOID * s, 0.0, VOID * c))?;
    let disk = circle_face(Ax2::from_pnt_dir(center, axis), VENT)?;
    prism_from_to(&hollow, &disk, None, axis, false, top.as_shape(), ball.as_shape())
}

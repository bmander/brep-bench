//! A frame with a gabled opening, and a round post on its floor extruded up to the ceiling.
//!
//! The post is a prism feature (BRepFeat_MakePrism) of the disk on the opening's floor, up to the two slopes of
//! the ceiling: it ends on both of them, across the ridge.

use crate::helpers::{circle_face, cut, extrude, face_through, faces_compound, polygon_face, prism_up_to, box_corners};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;

const FRAME: (f64, f64, f64) = (36.0, 20.0, 30.0);
const OPENING: [(f64, f64); 5] = [(4.0, 4.0), (32.0, 4.0), (32.0, 20.0), (20.0, 25.0), (4.0, 13.0)];
const POST_CENTER: (f64, f64) = (18.0, 10.0);
const POST_RADIUS: f64 = 4.0;

pub fn build() -> Result<Shape, Refusal> {
    let (dx, dy, dz) = FRAME;
    let frame = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(dx, dy, dz))?;
    let section: Vec<Pnt> = OPENING.iter().map(|&(x, z)| Pnt::new(x, -1.0, z)).collect();
    let opening = extrude(polygon_face(&section)?.as_shape(), Vec3::new(0.0, dy + 2.0, 0.0))?;
    let framed = cut(&frame, &opening)?;

    // The ceiling: the slopes from each upright wall's top to the ridge, picked by their middles.
    let mid = |a: (f64, f64), b: (f64, f64)| Pnt::new(0.5 * (a.0 + b.0), 0.5 * dy, 0.5 * (a.1 + b.1));
    let left = face_through(&framed, mid(OPENING[4], OPENING[3]))?;
    let right = face_through(&framed, mid(OPENING[3], OPENING[2]))?;
    let ceiling = faces_compound(&[left, right])?;

    let floor_z = OPENING[0].1;
    let center = Pnt::new(POST_CENTER.0, POST_CENTER.1, floor_z);
    let floor = face_through(&framed, center)?;
    let disk = circle_face(Ax2::from_pnt_dir(center, Dir::DZ), POST_RADIUS)?;
    prism_up_to(&framed, &disk, Some(&floor), Dir::DZ, true, &ceiling)
}

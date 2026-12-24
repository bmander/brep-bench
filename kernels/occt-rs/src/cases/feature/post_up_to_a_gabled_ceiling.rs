//! A frame with a gabled opening, and a round post on its floor extruded up to the ceiling.
//!
//! The post is extruded up to the next face: the cylinder runs from the floor past the ridge into
//! the frame's material above the ceiling, and the fuse trims it where it meets both slopes.

use crate::helpers::{box_corners, cut, cylinder, extrude, fuse, polygon_face};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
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

    let floor = OPENING[0].1;
    let ridge = OPENING.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    // Up to the face above: start on the floor, end inside the frame above the highest point of
    // the ceiling (the ridge), short of the frame's top.
    let top = 0.5 * (ridge + dz);
    let post = cylinder(
        Ax2::from_pnt_d(Pnt::new(POST_CENTER.0, POST_CENTER.1, floor), D::Z),
        POST_RADIUS,
        top - floor,
    )?;
    fuse(&framed, &post)
}

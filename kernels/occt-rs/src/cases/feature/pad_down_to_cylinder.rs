//! A square pad above a cylinder, extruded down to it (BRepFeat_MakePrism up to the cylinder's side) and joined.

use crate::helpers::{cylinder, face_through, polygon_face, prism_up_to};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 10.0;
const HALF_LENGTH: f64 = 20.0;
const HALF_SIDE: f64 = 3.0;
const SKETCH_Z: f64 = 15.0;

pub fn build() -> Result<Shape, Refusal> {
    let cyl = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-HALF_LENGTH, 0.0, 0.0), gp::DX),
        RADIUS,
        2.0 * HALF_LENGTH,
    )?;
    let side = face_through(&cyl, Pnt::new(0.0, 0.0, RADIUS))?;
    let (h, z) = (HALF_SIDE, SKETCH_Z);
    let square = polygon_face(&[Pnt::new(-h, -h, z), Pnt::new(h, -h, z), Pnt::new(h, h, z), Pnt::new(-h, h, z)])?;
    prism_up_to(&cyl, &square, None, Dir::DZ.reversed(), true, side.as_shape())
}

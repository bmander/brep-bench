//! A C-shaped bracket with a hole drilled down from the top of its upper arm until the gap below it: a prism
//! feature (BRepFeat_MakePrism) cut up to the arm's underside.

use crate::helpers::{circle_face, extrude, face_through, polygon_face, prism_up_to};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;

const SECTION: [(f64, f64); 8] = [
    (0.0, 0.0),
    (40.0, 0.0),
    (40.0, 6.0),
    (6.0, 6.0),
    (6.0, 24.0),
    (40.0, 24.0),
    (40.0, 30.0),
    (0.0, 30.0),
];
const RADIUS: f64 = 4.0;
const AXIS: (f64, f64) = (28.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = SECTION
        .iter()
        .map(|&(x, z)| Pnt::new(x, -10.0, z))
        .collect();
    let face = polygon_face(&pts)?;
    let bracket = extrude(face.as_shape(), Vec3::new(0.0, 20.0, 0.0))?;
    let (top_z, under_z) = (SECTION[6].1, SECTION[5].1);
    let mouth = Pnt::new(AXIS.0, AXIS.1, top_z);
    let top = face_through(&bracket, mouth)?;
    let under = face_through(&bracket, Pnt::new(AXIS.0, AXIS.1, under_z))?;
    let disk = circle_face(Ax2::from_pnt_dir(mouth, Dir::DZ), RADIUS)?;
    prism_up_to(&bracket, &disk, Some(&top), Dir::DZ.reversed(), false, under.as_shape())
}

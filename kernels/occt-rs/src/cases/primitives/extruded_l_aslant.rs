//! An L with a window, extruded aslant: one prism of the holed region along an oblique vector.

use crate::helpers::{extrude, polygon_face, polygon_wire};
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const OUTLINE: [(f64, f64); 6] = [
    (0.0, 0.0),
    (24.0, 0.0),
    (24.0, 8.0),
    (6.0, 8.0),
    (6.0, 20.0),
    (0.0, 20.0),
];
const WINDOW: [(f64, f64); 2] = [(12.0, 2.0), (20.0, 6.0)];
const DIRECTION: (f64, f64, f64) = (5.0, 9.0, 12.0);

pub fn build() -> Result<Shape, Refusal> {
    let outer: Vec<Pnt> = OUTLINE.iter().map(|&(x, y)| Pnt::new(x, y, 0.0)).collect();
    let face = polygon_face(&outer)?;
    let [(x0, y0), (x1, y1)] = WINDOW;
    // The hole runs clockwise, against the outline, so it bounds the face from inside.
    let window = polygon_wire(&[
        Pnt::new(x0, y0, 0.0),
        Pnt::new(x0, y1, 0.0),
        Pnt::new(x1, y1, 0.0),
        Pnt::new(x1, y0, 0.0),
    ])?;
    let holed = MakeFace::face_wire(&face, &window)?.face_result()?.clone();
    let (dx, dy, dz) = DIRECTION;
    extrude(holed.as_shape(), Vec3::new(dx, dy, dz))
}

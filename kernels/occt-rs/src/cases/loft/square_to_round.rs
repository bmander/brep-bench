//! A square-to-round transition: the kernel's developable loft, which joins the points of the square and the circle
//! that share a supporting plane, so that each side meets the nearest point of the circle (a flat triangle) and
//! each corner the quarter circle facing it (an oblique cone, tangent to the triangles beside it). The result is the
//! convex hull.

use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::DevelopableLoft;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const HALF: f64 = 20.0;
const RADIUS: f64 = 15.0;
const HEIGHT: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let h = HALF;
    let square = polygon_wire(&[
        Pnt::new(h, -h, 0.0),
        Pnt::new(h, h, 0.0),
        Pnt::new(-h, h, 0.0),
        Pnt::new(-h, -h, 0.0),
    ])?;
    let circle = circle_wire(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, HEIGHT), D::Z, D::X),
        RADIUS,
    )?;
    let mut loft = DevelopableLoft::new(true);
    loft.add_wire(&square);
    loft.add_wire(&circle);
    loft.build()?;
    Ok(loft.shape().clone())
}

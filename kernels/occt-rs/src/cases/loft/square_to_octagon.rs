//! A square-to-octagon transition: the kernel's developable loft, which joins the points of the two sections that
//! share a supporting plane, so that each corner of the square meets the whole side of the octagon facing it (a flat
//! triangle) and each side meets the side parallel to it (a flat trapezoid). The result is the convex hull.

use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::DevelopableLoft;
use occt_gp::Pnt;
use occt_topo::Shape;

const HEIGHT: f64 = 30.0;
const SQUARE: [[f64; 2]; 4] = [[20.0, -20.0], [20.0, 20.0], [-20.0, 20.0], [-20.0, -20.0]];
const OCTAGON: [[f64; 2]; 8] = [
    [6.0, -14.0],
    [14.0, -6.0],
    [14.0, 6.0],
    [6.0, 14.0],
    [-6.0, 14.0],
    [-14.0, 6.0],
    [-14.0, -6.0],
    [-6.0, -14.0],
];

fn section(corners: &[[f64; 2]], z: f64) -> Result<occt_topo::Wire, Refusal> {
    let pts: Vec<Pnt> = corners.iter().map(|&[x, y]| Pnt::new(x, y, z)).collect();
    polygon_wire(&pts)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut loft = DevelopableLoft::new(true);
    loft.add_wire(&section(&SQUARE, 0.0)?);
    loft.add_wire(&section(&OCTAGON, HEIGHT)?);
    loft.build()?;
    Ok(loft.shape().clone())
}

//! The sphere of radius 5 about the origin as a surface alone, thickened by 1 outward.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    // the ball's shell alone, its one face's normal pointing outward
    let skin = MakeOneAxis::sphere_center(Pnt::new(0.0, 0.0, 0.0), RADIUS).shell()?;
    thicken(skin.as_shape(), THICKNESS)
}

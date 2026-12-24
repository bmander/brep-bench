//! A bent sheet-metal flange thickened outside its bend: a flat floor, a bend of radius 2 and a flat wall,
//! tangent where they meet, thickened by 1 away from the bend's axis.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_geom::{Circle, Curve};
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const FLOOR: f64 = 10.0;
const BEND_RADIUS: f64 = 2.0;
const WALL: f64 = 10.0;
const WIDTH: f64 = 8.0;
const THICKNESS: f64 = 1.0;

/// The floor, the bend and the wall: the profile in the xz plane swept along +y.
fn sheet() -> Result<Shape, Refusal> {
    let r = BEND_RADIUS;
    let (start, bend, top) = (Pnt::new(-FLOOR, 0.0, 0.0), Pnt::new(r, 0.0, r), Pnt::new(r, 0.0, r + WALL));
    // the bend about (0, 0, r), from the origin (angle 0) to (r, 0, r) (angle pi/2)
    let circle = Circle::new(Ax2::new(Pnt::new(0.0, 0.0, r), Dir::new(0.0, -1.0, 0.0)?, Dir::new(0.0, 0.0, -1.0)?)?, r)?;
    let edges = [
        MakeEdge::from_points(&start, &Pnt::new(0.0, 0.0, 0.0))?.edge()?.clone(),
        MakeEdge::curve_params(&Arc::new(Curve::Circle(circle)), 0.0, FRAC_PI_2)?.edge()?.clone(),
        MakeEdge::from_points(&bend, &top)?.edge()?.clone(),
    ];
    let profile = MakeWire::from_edges(&edges)?.wire()?.clone();
    extrude(profile.as_shape(), Vec3::new(0.0, WIDTH, 0.0))
}

pub fn build() -> Result<Shape, Refusal> {
    // the profile runs from the floor to the wall, and swept along +y its faces' normals point out of the
    // bend, so outside is a positive distance
    thicken(&sheet()?, THICKNESS)
}

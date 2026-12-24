//! The variable round is the near side of a cone tangent to x=0 and y=0.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let s2 = 2.0_f64.sqrt();
    let s3 = 3.0_f64.sqrt();
    // The tangent rays lie in z=sqrt(2)*(x+y). Only the region above
    // that plane and outside the cone belongs to the discarded corner.
    let outer = MakeOneAxis::sphere_lat_angle(8.0, 0.0, PI / 2.0, PI / 2.0)?
        .solid()?
        .into_shape();
    let wall = cut(&outer, &sphere(Pnt::new(0.0, 0.0, 0.0), 2.0)?)?;
    let axis = Ax2::new(
        Pnt::new(0.0, 0.0, 0.0),
        Dir::new(1.0, 1.0, s2)?,
        Dir::new(1.0, -1.0, 0.0)?,
    )?;
    let cone_solid = cone(axis, 0.0, 12.0 / s3, 12.0)?;
    // The sloping base spans the entire corner inside the outer sphere.
    let base = polygon_face(&[
        Pnt::new(-1.0, -1.0, -2.0 * s2),
        Pnt::new(11.0, -1.0, 10.0 * s2),
        Pnt::new(-1.0, 11.0, 10.0 * s2),
    ])?;
    let corner = extrude(base.as_shape(), Vec3::new(0.0, 0.0, 20.0))?;
    cut(&wall, &cut(&corner, &cone_solid)?)
}

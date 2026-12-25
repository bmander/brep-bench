//! A box slid along the plane of its faces.

use crate::helpers::box_corners;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let box_shape = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 6.0, 4.0))?;
    Ok(sweep_solid(
        &box_shape,
        &Motion::slide(Vec3::new(8.0, 5.0, 0.0)),
        0.0,
        1.0,
    )?)
}

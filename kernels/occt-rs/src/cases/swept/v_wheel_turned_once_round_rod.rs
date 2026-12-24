//! A rod grooved by a leaning V wheel turned once round it.

use crate::helpers::{cylinder_z, polygon_face, revolve};
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let (s20, c20) = 20f64.to_radians().sin_cos();
    let half = 2.5 * 30f64.to_radians().tan();
    let triangle = polygon_face(&[
        Pnt::new(4.0, 0.0, 10.0),
        Pnt::new(6.5, half * s20, 10.0 + half * c20),
        Pnt::new(6.5, -half * s20, 10.0 - half * c20),
    ])?;
    let wheel = revolve(
        triangle.as_shape(),
        Ax1::new(Pnt::new(14.0, 0.0, 10.0), Dir::new(0.0, s20, c20)?),
        2.0 * PI,
    )?;
    let rod = cylinder_z(5.0, 20.0)?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(&rod, &wheel, &Motion::turn(axis), 0.0, 2.0 * PI)?)
}

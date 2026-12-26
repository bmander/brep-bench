//! A rod with a helical V groove ground by a sharp-rimmed wheel screwed along it.

use crate::helpers::{cylinder_z, polygon_face, revolve};
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let lead = 30.0;
    let h = (2.0 * PI * 4.5 / lead).atan();
    let along = (0.0, h.cos(), -h.sin());
    let s = 2.5 * 30f64.to_radians().tan();
    let tip = Pnt::new(4.0, 0.0, 0.0);
    let c1 = Pnt::new(6.5, s * along.1, s * along.2);
    let c2 = Pnt::new(6.5, -s * along.1, -s * along.2);
    let triangle = polygon_face(&[tip, c1, c2])?;
    let axis = Ax1::new(
        Pnt::new(14.0, 0.0, 0.0),
        Dir::new(along.0, along.1, along.2)?,
    );
    let wheel = revolve(triangle.as_shape(), axis, 2.0 * PI)?;
    let rod = cylinder_z(5.0, 20.0)?;
    let screw_axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &rod,
        &wheel,
        &Motion::screw(screw_axis, lead),
        (-144f64).to_radians(),
        384f64.to_radians(),
    )?)
}

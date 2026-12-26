//! A rod grooved by a wheel screwed along it.

use crate::helpers::{cylinder_z, torus};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lead = 30.0;
    let h = (2.0 * std::f64::consts::PI * 5.5 / lead).atan();
    let wheel = torus(
        Ax2::new(
            Pnt::new(11.5, 0.0, 0.0),
            Dir::new(0.0, h.cos(), -h.sin())?,
            Dir::new(1.0, 0.0, 0.0)?,
        )?,
        6.0,
        2.0,
    )?;
    let rod = cylinder_z(5.0, 20.0)?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &rod,
        &wheel,
        &Motion::screw(axis, lead),
        (-108f64).to_radians(),
        348f64.to_radians(),
    )?)
}

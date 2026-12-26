//! A rod threaded by a cone's point.

use crate::helpers::{cone, cylinder_z};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let bit = cone(
        Ax2::new(
            Pnt::new(4.0, 0.0, 0.0),
            Dir::new(1.0, 0.0, 0.0)?,
            Dir::new(0.0, 1.0, 0.0)?,
        )?,
        0.0,
        8.0 * 30f64.to_radians().tan(),
        8.0,
    )?;
    let rod = cylinder_z(5.0, 20.0)?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &rod,
        &bit,
        &Motion::screw(axis, 6.0),
        (-90f64).to_radians(),
        1350f64.to_radians(),
    )?)
}

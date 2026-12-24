//! A helical groove milled by a drum leaning to the screw's axis.

use crate::helpers::{cylinder, polygon_face, revolve};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

/// The ring sector r ∈ [8, 12], z ∈ [−1, 1], polar angle 0°..60°.
pub(crate) fn ring_sector() -> Result<Shape, Refusal> {
    let section = polygon_face(&[
        Pnt::new(8.0, 0.0, -1.0),
        Pnt::new(12.0, 0.0, -1.0),
        Pnt::new(12.0, 0.0, 1.0),
        Pnt::new(8.0, 0.0, 1.0),
    ])?;
    revolve(
        section.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?),
        60f64.to_radians(),
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let block = ring_sector()?;
    let (s, c) = 25f64.to_radians().sin_cos();
    let base = Pnt::new(10.0, -1.5 * s, -1.5 * c);
    let drum = cylinder(
        Ax2::new(base, Dir::new(0.0, s, c)?, Dir::new(1.0, 0.0, 0.0)?)?,
        0.8,
        3.0,
    )?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &block,
        &drum,
        &Motion::screw(axis, 1.0),
        (-140f64).to_radians(),
        140f64.to_radians(),
    )?)
}

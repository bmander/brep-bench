//! A tilted rod grooved by a wheel screwed along it.

use crate::helpers::{cylinder, torus};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let u = (2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0);
    let v = (2.0 / 3.0, 1.0 / 3.0, -2.0 / 3.0);
    let w = (1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0);
    let lead = 30.0;
    let h = (2.0 * std::f64::consts::PI * 5.5 / lead).atan();
    let (c, s) = (h.cos(), h.sin());
    let wheel_axis = Dir::new(c * v.0 - s * w.0, c * v.1 - s * w.1, c * v.2 - s * w.2)?;
    let wheel = torus(
        Ax2::new(
            Pnt::new(11.5 * u.0, 11.5 * u.1, 11.5 * u.2),
            wheel_axis,
            Dir::new(u.0, u.1, u.2)?,
        )?,
        6.0,
        2.0,
    )?;
    let rod = cylinder(
        Ax2::new(
            Pnt::new(0.0, 0.0, 0.0),
            Dir::new(w.0, w.1, w.2)?,
            Dir::new(u.0, u.1, u.2)?,
        )?,
        5.0,
        20.0,
    )?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(w.0, w.1, w.2)?);
    Ok(sweep_cut(
        &rod,
        &wheel,
        &Motion::screw(axis, lead),
        (-108f64).to_radians(),
        348f64.to_radians(),
    )?)
}

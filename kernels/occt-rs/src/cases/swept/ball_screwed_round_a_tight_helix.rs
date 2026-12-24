//! A ball screwed round a helix tighter than itself.

use crate::helpers::sphere;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

/// The ball of radius `2 scale` screwed two turns round the axis through the origin along
/// `w`, its center starting at `1.5 scale u`, rising `3 scale` a turn.
pub(crate) fn build_on(
    scale: f64,
    u: (f64, f64, f64),
    w: (f64, f64, f64),
) -> Result<Shape, Refusal> {
    let c = 1.5 * scale;
    let ball = sphere(Pnt::new(c * u.0, c * u.1, c * u.2), 2.0 * scale)?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(w.0, w.1, w.2)?);
    Ok(sweep_solid(
        &ball,
        &Motion::screw(axis, 3.0 * scale),
        0.0,
        4.0 * PI,
    )?)
}

pub fn build() -> Result<Shape, Refusal> {
    build_on(1.0, (1.0, 0.0, 0.0), (0.0, 0.0, 1.0))
}

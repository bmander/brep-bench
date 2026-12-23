//! Two concentric sleeves from z = 0 to z = 12, of radii 8 to 11 and 11 to 14, each with a window of
//! 60° cut right through its wall between z = 3 and z = 9, united. The inner window is over the angles
//! [0, w], the outer over [φ, φ + w], φ = w ∓ `shift`, so that they just overlap or just miss. Each
//! window is cut by a sector running past both sides of its sleeve's wall.
use crate::params::param;
use crate::solids::boolean::{cut, union};
use crate::solids::p;
use crate::solids::swept::ring_sector;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};
use std::f64::consts::FRAC_PI_3 as W;

/// The sleeve from radius `r0` to `r1`, with its window from the angle `from`.
fn sleeve(r0: f64, r1: f64, from: f64) -> Result<BrepSolid, Refusal> {
    let z = p(0.0, 0.0, 1.0);
    let bar = make_cylinder_brep(p(0.0, 0.0, 0.0), z, r1, 12.0)?;
    let bore = make_cylinder_brep(p(0.0, 0.0, -1.0), z, r0, 14.0)?;
    let window = ring_sector(r0 - 1.0, r1 + 1.0, 3.0, 9.0, from, from + W)?;
    Ok(cut(&cut(&bar, &bore)?, &window)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let (open_port, shift) = (param("open_port", 1.0), param("shift", 0.001));
    let phi = W + (1.0 - 2.0 * open_port) * shift;
    Ok(union(&sleeve(8.0, 11.0, 0.0)?, &sleeve(11.0, 14.0, phi)?)?)
}

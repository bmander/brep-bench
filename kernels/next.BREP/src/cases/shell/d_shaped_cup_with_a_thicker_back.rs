//! The cylinder of radius 20 about the z axis from z = 0 to z = 30, kept where x ≥ −12, shelled
//! inward and open at its top with three thicknesses: 3 at the round wall, 4 at the flat back and 5
//! at the floor.
//!
//! The kernel's shell has one thickness. So the cup is its outside, a D extruded up, less its
//! cavity, the D within 17 of the axis and at x ≥ −8, extruded from z = 5 out through the top.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_arc, make_line, BrepSolid};

/// The disk of `radius` about the z axis kept where x ≥ −`back`, extruded from z = `foot` to `top`.
fn d_shape(radius: f64, back: f64, foot: f64, top: f64) -> Result<BrepSolid, Refusal> {
    let half = (radius * radius - back * back).sqrt();
    let end = half.atan2(-back);
    let arc = make_arc(p(0.0, 0.0, foot), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), radius, -end, end)?;
    let flat = make_line(p(-back, half, foot), p(-back, -half, foot))?;
    Ok(extrude_profile_brep(&[arc, flat], p(0.0, 0.0, 1.0), top - foot)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(cut(&d_shape(20.0, 12.0, 0.0, 30.0)?, &d_shape(17.0, 8.0, 5.0, 35.0)?)?)
}

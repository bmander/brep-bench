//! A square column from z = 0 to z = 40, its section at height z the square of side 30 − z/2
//! centred on the z axis and turned about it, right-handed, by 4.5° for every unit of height, its
//! corners on four conical spirals, its walls ruled by horizontal segments between them.
//!
//! The loft from the square of side 30 at z = 0 to the square of side 10 at z = 40 along the four
//! spirals through their corners.
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{helix_sample_points, interpolate_curve, loft_profile_brep_on_guides, BrepSolid, NurbsCurve, Vec3};
use std::f64::consts::{FRAC_PI_4, SQRT_2};

fn spiral(corner: usize) -> Result<NurbsCurve, Refusal> {
    let start = (2.0 * corner as f64 - 1.0) * FRAC_PI_4;
    let (points, at) = helix_sample_points(p(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0),
        Some(Vec3::new(1.0, 0.0, 0.0)), 15.0 * SQRT_2, 5.0 * SQRT_2, 80.0, 0.5, start, false)?;
    Ok(interpolate_curve(&points, 5, &at)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let foot = polygon(&[p(15.0, -15.0, 0.0), p(15.0, 15.0, 0.0), p(-15.0, 15.0, 0.0),
        p(-15.0, -15.0, 0.0)])?;
    let head = polygon(&[p(-5.0, 5.0, 40.0), p(-5.0, -5.0, 40.0), p(5.0, -5.0, 40.0),
        p(5.0, 5.0, 40.0)])?;
    let guides = (0..4).map(spiral).collect::<Result<Vec<_>, _>>()?;
    Ok(loft_profile_brep_on_guides(&foot, &head, &guides)?)
}

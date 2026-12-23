//! The catenoid ρ = 4 cosh u, z = 4u, −1 ≤ u ≤ 1, thickened by 1/2 to each side by the kernel's
//! thickener, its rims closed by the normals at the sheet's ends. The hyperbolic cosine is not a
//! rational function, so the meridian is a quintic spline through 65 of its points, within 1e-11 of
//! it, revolved a whole turn into the sheet.
use crate::solids::offset::thicken_both;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{interpolate_curve, make_revolution, BrepSolid};
use std::f64::consts::TAU;

pub fn build() -> Result<BrepSolid, Refusal> {
    let u: Vec<f64> = (0..=64).map(|i| i as f64 / 32.0 - 1.0).collect();
    let points: Vec<_> = u.iter().map(|&u| p(4.0 * u.cosh(), 0.0, 4.0 * u)).collect();
    let meridian = interpolate_curve(&points, 5, &u)?;
    let sheet = make_revolution(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), &meridian, TAU)?;
    thicken_both(&sheet, &[], 1.0)
}

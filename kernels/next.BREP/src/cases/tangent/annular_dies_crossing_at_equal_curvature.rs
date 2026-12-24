//! The union of two rings of revolution about the z axis standing on z = 0, their top meridians
//! ρ = 4 + t − t⁵/5, z = 2 ± 2t³/3, −1 ≤ t ≤ 1: they cross on the circle ρ = 4, z = 2 with the same
//! tangent and curvature. Each profile is closed to the floor by uprights at its ends and revolved;
//! the meridians are Bézier curves of degree 5, exactly.
use crate::solids::boolean::union;
use crate::solids::p;
use crate::solids::sweep::bezier_of;
use crate::Refusal;
use brep_kernel::{make_line, revolve_profile_brep, BrepSolid};
use std::f64::consts::TAU;

fn die(sign: f64) -> Result<BrepSolid, Refusal> {
    let at = |s: f64| {
        let t = 2.0 * s - 1.0;
        p(4.0 + t - t.powi(5) / 5.0, 0.0, 2.0 + sign * 2.0 * t.powi(3) / 3.0)
    };
    let (inner, outer) = (at(0.0), at(1.0));
    let foot = |q: brep_kernel::Vec3| p(q.x, 0.0, 0.0);
    let profile = [
        make_line(foot(inner), foot(outer))?,
        make_line(foot(outer), outer)?,
        bezier_of(5, at)?.reversed()?,
        make_line(inner, foot(inner))?,
    ];
    Ok(revolve_profile_brep(&profile, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), TAU)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(union(&die(-1.0)?, &die(1.0)?)?)
}

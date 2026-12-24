//! Everything a ring torus about the z axis, of radii `major` and `minor`, passes through as it slides
//! `travel` along +x without turning, at least its hole's width.
//!
//! As `swept/ring-slid-flat-past-its-hole`: the wheel with its hole filled where it starts and where
//! it stops, and between them its outline slid from the one to the other (`solids::sweep::torus_slid_up`,
//! proved there). That helper slides a wheel whose axis is along y up the z axis; the rotation
//! (x, y, z) ↦ (z, x, y) carries its axis onto z and its slide onto x.
use crate::params::param;
use crate::solids::boolean::union;
use crate::solids::p;
use crate::solids::sweep::{moved, torus_slid_up};
use crate::Refusal;
use brep_kernel::{AffineTransform, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (major, minor, travel) = (param("major", 10.0), param("minor", 3.0), param("travel", 24.0));
    let onto = AffineTransform::new([
        0.0, 0.0, 1.0, 0.0, //
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ])?;
    let mut parts = Vec::new();
    for part in torus_slid_up(p(0.0, 0.0, 0.0), major, minor, travel)? {
        parts.push(moved(&part, onto)?);
    }
    Ok(union(&union(&parts[0], &parts[1])?, &parts[2])?)
}

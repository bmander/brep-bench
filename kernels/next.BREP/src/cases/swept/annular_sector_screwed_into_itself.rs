//! Everything the quarter ring 2 ≤ ρ ≤ 5, x, y ≥ 0, 0 ≤ z ≤ 5 passes through as it turns about the z axis
//! through a turn and a half, rising 1 a radian.
//!
//! The kernel's sweep of a solid takes convex polyhedra and solids of revolution, and this is neither.
//! But a point the sector covers at some moment it either covers at the start, or was entered since
//! through a face the motion goes out by: the flat x = 0 it turns toward, or the top it rises by. So
//! the sweep is the union of three solids: the sector where it starts, its flat face x = 0 screwed (`screw_profile_brep`),
//! and its top carried up the axis and turned as it goes (`solids::sweep::twisted_up`).
use crate::solids::boolean::union;
use crate::solids::sweep::twisted_up;
use crate::solids::swept::ring_sector;
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{make_arc, make_line, screw_profile_brep, BrepSolid};
use std::f64::consts::{FRAC_PI_2, PI};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (o, x, y, z) = (p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(0.0, 0.0, 1.0));
    let turn = 3.0 * PI;
    let sector = ring_sector(2.0, 5.0, 0.0, 5.0, 0.0, FRAC_PI_2)?;
    let flat = polygon(&[p(0.0, 2.0, 0.0), p(0.0, 5.0, 0.0), p(0.0, 5.0, 5.0), p(0.0, 2.0, 5.0)])?;
    let screwed = screw_profile_brep(&flat, o, z, 1.0, turn)?;
    let up = p(0.0, 0.0, 5.0);
    let top = [
        make_line(p(2.0, 0.0, 5.0), p(5.0, 0.0, 5.0))?,
        make_arc(up, x, y, 5.0, 0.0, FRAC_PI_2)?,
        make_line(p(0.0, 5.0, 5.0), p(0.0, 2.0, 5.0))?,
        make_arc(up, x, y, 2.0, 0.0, FRAC_PI_2)?.reversed()?,
    ];
    let risen = twisted_up(&top, 5.0, turn, turn)?;
    Ok(union(&union(&sector, &screwed)?, &risen)?)
}

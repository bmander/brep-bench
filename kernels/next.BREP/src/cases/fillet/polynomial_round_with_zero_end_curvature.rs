//! The block from the origin to (10, 8, 6), the corner (10, 0) of its section replaced over its full
//! height by the curve the case gives, of zero curvature at both its ends:
//! (10 − 3X(1) + 3X(t), 3Y(t)), X = t − 9t⁵/5 + 2t⁶ − 4t⁷/7, Y = 2t³ − t⁴. The kernel's blends have
//! sections of their own, so the section is drawn with this one, exactly, as a Bézier curve of degree
//! 7, and extruded.
use crate::solids::p;
use crate::solids::sweep::bezier_of;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_line, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let x = |t: f64| t - 1.8 * t.powi(5) + 2.0 * t.powi(6) - 4.0 / 7.0 * t.powi(7);
    let from = 10.0 - 3.0 * x(1.0);
    let round = bezier_of(7, |t| p(from + 3.0 * x(t), 3.0 * (2.0 * t.powi(3) - t.powi(4)), 0.0))?;
    let section = [
        make_line(p(0.0, 0.0, 0.0), p(from, 0.0, 0.0))?,
        round,
        make_line(p(10.0, 3.0, 0.0), p(10.0, 8.0, 0.0))?,
        make_line(p(10.0, 8.0, 0.0), p(0.0, 8.0, 0.0))?,
        make_line(p(0.0, 8.0, 0.0), p(0.0, 0.0, 0.0))?,
    ];
    Ok(extrude_profile_brep(&section, p(0.0, 0.0, 1.0), 6.0)?)
}

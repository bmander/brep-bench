//! The prism from z = 0 to z = 2 on the case's loop. Each long side is the cubic through its four
//! points, which is the parabola y = x(x - 9)/45 and its mirror in y = 1, of slope 1/5 at its ends;
//! each end is closed by two cubic Bezier curves meeting upright at the apex.
use crate::solids::p;
use crate::solids::sweep::bezier;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let q = |x: f64, y: f64| p(x, y, 0.0);
    // one unit along the sides' end tangents
    let (c, s) = (5.0 / 26.0_f64.sqrt(), 1.0 / 26.0_f64.sqrt());
    let outline = [
        bezier(&[q(0.0, 0.0), q(3.0, -0.6), q(6.0, -0.6), q(9.0, 0.0)])?,
        bezier(&[q(9.0, 0.0), q(9.0 + c, s), q(10.0, 0.0), q(10.0, 1.0)])?,
        bezier(&[q(10.0, 1.0), q(10.0, 2.0), q(9.0 + c, 2.0 - s), q(9.0, 2.0)])?,
        bezier(&[q(9.0, 2.0), q(6.0, 2.6), q(3.0, 2.6), q(0.0, 2.0)])?,
        bezier(&[q(0.0, 2.0), q(-c, 2.0 - s), q(-1.0, 2.0), q(-1.0, 1.0)])?,
        bezier(&[q(-1.0, 1.0), q(-1.0, 0.0), q(-c, s), q(0.0, 0.0)])?,
    ];
    Ok(extrude_profile_brep(&outline, p(0.0, 0.0, 1.0), 2.0)?)
}

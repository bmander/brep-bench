//! The six-faced solid between the rectangle at z = 0 and the one with bowed long edges at z = 3:
//! the kernel's loft of the two loops, each side face ruled between two corresponding edges and
//! every edge one record its two faces share.
use crate::solids::p;
use crate::solids::sweep::bezier;
use crate::Refusal;
use brep_kernel::{loft_profile_brep, make_line, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let loop_at = |z: f64, bow: f64| -> Result<Vec<_>, String> {
        let long = |s: f64| [p(-3.0 * s, -2.0 * s, z), p(-s, -bow * s, z), p(s, -bow * s, z), p(3.0 * s, -2.0 * s, z)];
        Ok(vec![bezier(&long(1.0))?, make_line(p(3.0, -2.0, z), p(3.0, 2.0, z))?,
            bezier(&long(-1.0))?, make_line(p(-3.0, 2.0, z), p(-3.0, -2.0, z))?])
    };
    Ok(loft_profile_brep(&[loop_at(0.0, 2.0)?, loop_at(3.0, 2.6)?])?)
}

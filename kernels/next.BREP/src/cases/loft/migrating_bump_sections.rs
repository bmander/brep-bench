//! The loft through the case's three sections, corresponding edges at equal parameter, each
//! through its three points as one curve quadratic in z.
use crate::solids::p;
use crate::solids::revolved_wall::cubic_of_five;
use crate::Refusal;
use brep_kernel::{loft_profile_brep, make_line, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let section = |z: f64, h: [f64; 3]| -> Result<Vec<_>, String> {
        let top = cubic_of_five([p(3.0, 2.0, z), p(1.5, 2.0 + h[2], z), p(0.0, 2.0 + h[1], z), p(-1.5, 2.0 + h[0], z), p(-3.0, 2.0, z)])?;
        Ok(vec![make_line(p(-3.0, 0.0, z), p(3.0, 0.0, z))?, make_line(p(3.0, 0.0, z), p(3.0, 2.0, z))?,
            top, make_line(p(-3.0, 2.0, z), p(-3.0, 0.0, z))?])
    };
    Ok(loft_profile_brep(&[section(0.0, [1.2, 0.3, 0.0])?, section(2.0, [0.3, 1.2, 0.3])?, section(4.0, [0.0, 0.3, 1.2])?])?)
}

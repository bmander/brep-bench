//! A cube bored along three skew axes, hollowed inward to leave seven separate cavities.
use crate::solids::p;
use crate::solids::shell::less;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, offset_shell_closed, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut body = make_box_brep(p(-6.0, -6.0, -6.0), 12.0, 12.0, 12.0)?;
    for (start, axis) in [
        (p(-7.0, 2.0, -2.0), p(1.0, 0.0, 0.0)),
        (p(-2.0, -7.0, 2.0), p(0.0, 1.0, 0.0)),
        (p(2.0, -2.0, -7.0), p(0.0, 0.0, 1.0)),
    ] {
        let bore = make_cylinder_brep(start, axis, 1.0, 14.0)?;
        body = less(&body, &bore)?;
    }
    Ok(offset_shell_closed(&body, 1.75)?.solid)
}

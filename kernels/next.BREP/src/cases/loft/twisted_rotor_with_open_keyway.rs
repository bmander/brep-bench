//! The 8 × 6 section with a 2 × 1 notch in its top side, from z = 0 to z = 12, turned about the z axis
//! by 22.5° for each unit of height, three quarters of a turn in all, with a bore of radius 1 on the
//! axis: the kernel's twisted sweep of the outline up the axis (`solids::sweep::twisted_up`), then the
//! bore, a cylinder running past both ends, cut from it.
use crate::solids::boolean::cut;
use crate::solids::sweep::twisted_up;
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};
use std::f64::consts::PI;

pub fn build() -> Result<BrepSolid, Refusal> {
    let foot = polygon(&[
        p(-4.0, -3.0, 0.0), p(4.0, -3.0, 0.0), p(4.0, 3.0, 0.0), p(1.0, 3.0, 0.0),
        p(1.0, 2.0, 0.0), p(-1.0, 2.0, 0.0), p(-1.0, 3.0, 0.0), p(-4.0, 3.0, 0.0),
    ])?;
    let rotor = twisted_up(&foot, 0.0, 12.0, 1.5 * PI)?;
    Ok(cut(&rotor, &make_cylinder_brep(p(0.0, 0.0, -1.0), p(0.0, 0.0, 1.0), 1.0, 14.0)?)?)
}

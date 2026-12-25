//! A disc of radius 10 about the z axis, from z = 0 to z = 6, with a through bore of radius 4 about
//! the upright line through (4, 0). The bore's wall is moved d − 4 along +x, d = 6 ± `step`, the two
//! ends and the rim staying on their surfaces: short of the rim, or out through it.
use crate::params::param;
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::solids::shell::face_at;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, move_faces, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (breakout, step) = (param("breakout", 1.0), param("step", 1.0));
    let d = 6.0 + (2.0 * breakout - 1.0) * step;
    let z = p(0.0, 0.0, 1.0);
    let disc = make_cylinder_brep(p(0.0, 0.0, 0.0), z, 10.0, 6.0)?;
    let bored = cut(&disc, &make_cylinder_brep(p(4.0, 0.0, -1.0), z, 4.0, 8.0)?)?;
    let wall = face_at(&bored, p(4.0 - 8f64.sqrt(), 8f64.sqrt(), 3.0))?;
    Ok(move_faces(&bored, &[wall], p(d - 4.0, 0.0, 0.0))?)
}

//! The common part of two vaults over the square [−3, 3]², each standing on z = 0, one under the
//! parabolic cylinder z = 5 − x²/3 and the other under z = 5 − y²/3. Each is its section, the parabola
//! as one quadratic Bézier arc over the floor and two uprights, extruded across the square.
use crate::solids::boolean::common;
use crate::solids::p;
use crate::solids::sweep::bezier;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_line, BrepSolid, Vec3};

/// The vault whose section runs along `across` and is extruded along `along`.
fn vault(across: Vec3, along: Vec3) -> Result<BrepSolid, Refusal> {
    let at = |s: f64, z: f64| across.scale(s).add(along.scale(-3.0)).add(p(0.0, 0.0, z));
    let section = [
        make_line(at(-3.0, 0.0), at(3.0, 0.0))?,
        make_line(at(3.0, 0.0), at(3.0, 2.0))?,
        bezier(&[at(3.0, 2.0), at(0.0, 8.0), at(-3.0, 2.0)])?,
        make_line(at(-3.0, 2.0), at(-3.0, 0.0))?,
    ];
    Ok(extrude_profile_brep(&section, along, 6.0)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let (x, y) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
    Ok(common(&vault(x, y)?, &vault(y, x)?)?)
}

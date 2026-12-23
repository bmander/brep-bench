//! A shaft about the z axis, of radius 10 from z = −10 to 4 and 6 from 4 to 10, with the groove cut
//! round the larger diameter by the torus (ρ − 10)² + z² ≤ 4. Its shoulder, the flat ring at z = 4, is
//! moved down by 4 to z = 0, halfway through the groove: the smaller cylinder runs on down to it, and
//! the upper half of the groove and the short wall above it go.
use crate::solids::boolean::{cut, union};
use crate::solids::p;
use crate::solids::shell::face_at;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, make_torus_brep, move_faces, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let z = p(0.0, 0.0, 1.0);
    let shaft = union(
        &make_cylinder_brep(p(0.0, 0.0, -10.0), z, 10.0, 14.0)?,
        &make_cylinder_brep(p(0.0, 0.0, 4.0), z, 6.0, 6.0)?,
    )?;
    let grooved = cut(&shaft, &make_torus_brep(p(0.0, 0.0, 0.0), z, 10.0, 2.0)?)?;
    let shoulder = face_at(&grooved, p(0.0, 8.0, 4.0))?;
    Ok(move_faces(&grooved, &[shoulder], p(0.0, 0.0, -4.0))?)
}

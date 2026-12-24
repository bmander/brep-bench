//! The ring torus about the z axis of radii 15 and 4, cut lengthwise in the half plane y = 0, x > 0
//! and round its tube at the outer equator, united with the boss 15 ≤ x ≤ 24, y² + z² ≤ 4 across both
//! cuts. The boss's wall and its flat end, in as many faces as they are, are deleted: the torus runs
//! on across its foot. They are the faces of the united solid that are not on the torus.
use crate::solids::boolean::union;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{
    delete_faces_and_heal, make_cylinder_brep, make_torus_brep, AnalyticSurface, BrepSolid,
};

pub fn build() -> Result<BrepSolid, Refusal> {
    let ring = make_torus_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 15.0, 4.0)?;
    let boss = make_cylinder_brep(p(15.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 2.0, 9.0)?;
    let united = union(&ring, &boss)?;
    let faces: Vec<u64> = united.shells.iter().flat_map(|shell| &shell.faces)
        .filter(|face| !matches!(face.surface.analytic(), Some(AnalyticSurface::Torus { .. })))
        .map(|face| face.id)
        .collect();
    Ok(delete_faces_and_heal(&united, &faces)?)
}

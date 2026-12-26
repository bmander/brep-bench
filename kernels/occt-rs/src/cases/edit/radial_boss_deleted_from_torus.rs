//! Delete the exposed boss across both seams of the neighbouring torus.

use crate::helpers::*;
use crate::Refusal;
use occt_geom::Surface;
use occt_gp::{Ax2, Dir, Pnt};
use occt_shapefix::shape::ShapeFixShape;
use occt_topo::brep::tool as bt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let ring = torus(Ax2::default(), 15.0, 4.0)?;
    let axis = Ax2::from_pnt_dir(Pnt::new(15.0, 0.0, 0.0), Dir::DX);
    let part = fuse(&ring, &cylinder(axis, 2.0, 9.0)?)?;
    let boss: Vec<_> = all_faces(&part)
        .into_iter()
        .filter(|f| {
            matches!(
                bt::surface(f).0.as_deref(),
                Some(Surface::Cylinder(_)) | Some(Surface::Plane(_))
            )
        })
        .collect();
    // Repair the periodic seam p-curves after closing the opening.
    let mut def = occt_bop::Defeaturing::new();
    def.set_shape(part.clone());
    def.add_faces_to_remove(boss.iter().cloned());
    def.set_run_parallel(false);
    def.build();
    if !def.is_done() {
        let kinds: Vec<String> = def.report().errors().iter().map(|a| format!("{:?}", a.kind)).collect();
        return Err(Refusal(format!(
            "could not delete the {} faces of the boss: {}",
            boss.len(),
            kinds.join(", ")
        )));
    }
    let mut repair = ShapeFixShape::from_shape(def.shape());
    repair.perform();
    Ok(repair.shape().clone())
}

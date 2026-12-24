//! Two flat faces meeting square at a crease, thickened by 1 to the outside of the crease with the
//! corner rounded: the general offset engine's thickening with the arc join (each face moved, the
//! gap at the crease closed by a tube about it, walls between the sheet's free boundary and its
//! moved copy).

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const LEG: f64 = 10.0;
const WIDTH: f64 = 8.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let sheet = creased_sheet(
        &[
            Pnt::new(LEG, 0.0, 0.0),
            Pnt::new(0.0, 0.0, 0.0),
            Pnt::new(0.0, 0.0, LEG),
        ],
        Vec3::new(0.0, WIDTH, 0.0),
    )?;
    // the outside of the crease is below the floor (−z)
    let n = flat_face_normal_at(&sheet, Pnt::new(0.5 * LEG, 0.5 * WIDTH, 0.0))?;
    let distance = if n.z() < 0.0 { THICKNESS } else { -THICKNESS };
    thicken_by_arc(&sheet, distance)
}

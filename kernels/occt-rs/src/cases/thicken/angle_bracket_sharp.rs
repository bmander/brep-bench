//! Two flat faces meeting square along a crease, thickened by 1 to the outside of the crease with the
//! corner kept sharp: MakeOffset's thickening with the intersection join (each face moved, the moved
//! faces extended until they meet, walls between the sheet's free boundary and its moved copy).

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::JoinType;
use occt_topo::Shape;

const LEG: f64 = 10.0;
const WIDTH: f64 = 8.0;
const THICKNESS: f64 = 1.0;
const CREASE_DEG: f64 = 90.0;

pub fn build() -> Result<Shape, Refusal> {
    let (s, c) = CREASE_DEG.to_radians().sin_cos();
    let sheet = creased_sheet(
        &[
            Pnt::new(LEG, 0.0, 0.0),
            Pnt::new(0.0, 0.0, 0.0),
            Pnt::new(LEG * c, 0.0, LEG * s),
        ],
        Vec3::new(0.0, WIDTH, 0.0),
    )?;
    // the outside of the crease is below the floor (−z)
    let n = flat_face_normal_at(&sheet, Pnt::new(0.5 * LEG, 0.5 * WIDTH, 0.0))?;
    let distance = if n.z() < 0.0 { THICKNESS } else { -THICKNESS };
    thicken_joined(&sheet, distance, JoinType::Intersection)
}

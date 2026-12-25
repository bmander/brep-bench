//! The ellipsoid x²/36 + y²/16 + z²/9 ≤ 1 with everything below z = 0 cut away: the kernel's ellipsoid primitive,
//! cut by a block that reaches past it everywhere but at z = 0.

use crate::helpers::{box_corners, common};
use crate::Refusal;
use occt_gp::Pnt;
use occt_prim::MakeEllipsoid;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = MakeEllipsoid::new(6.0, 4.0, 3.0)?.shape()?;
    let above = box_corners(Pnt::new(-10.0, -10.0, 0.0), Pnt::new(10.0, 10.0, 10.0))?;
    common(&solid, &above)
}

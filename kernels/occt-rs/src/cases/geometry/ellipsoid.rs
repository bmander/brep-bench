//! The ellipsoid x²/36 + y²/16 + z²/9 ≤ 1, from the kernel's ellipsoid primitive: the unit sphere's exact rational
//! B-spline mapped by diag(6, 4, 3), as OCCT's GTransform of a sphere makes it.

use crate::Refusal;
use occt_prim::MakeEllipsoid;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Ok(MakeEllipsoid::new(6.0, 4.0, 3.0)?.shape()?)
}

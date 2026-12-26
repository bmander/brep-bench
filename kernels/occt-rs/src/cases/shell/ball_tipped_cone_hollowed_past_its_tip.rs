//! A cone with its tip rounded by a ball of radius 1, hollowed to a wall 1.5 thick with no opening:
//! the solid less its inner parallel body (MakeThickSolid's closed hollow). The inner body is the
//! offset engine's, the ball shrunk away and the moved side cut at its apex.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const WALL: f64 = 1.5;

fn ball_tipped_cone() -> Result<Shape, Refusal> {
    // the cone on z, base radius 6 at z = 0, apex at z = 12; a ball of radius 1 tangent to its side
    let root = 5.0_f64.sqrt();
    let ax = Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ, Dir::DX)?;
    let frustum = cone(ax, 6.0, 2.0 / root, 12.0 - 4.0 / root)?;
    let tip = sphere(Pnt::new(0.0, 0.0, 12.0 - root), 1.0)?;
    fuse(&frustum, &tip)
}

pub fn build() -> Result<Shape, Refusal> {
    hollow_closed(&ball_tipped_cone()?, WALL)
}

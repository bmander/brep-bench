//! A cone with its tip rounded by a ball of radius 1, shrunk by 2, twice the ball: the general offset engine in
//! its complete intersection mode. The ball's face shrinks away and the moved side runs on to its
//! own apex, where the face is cut (a deliberate departure: OCCT keeps the face past the apex and
//! leaves the shell open).

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const SHRINK: f64 = 2.0;

fn ball_tipped_cone() -> Result<Shape, Refusal> {
    // the cone on z, base radius 6 at z = 0, apex at z = 12; a ball of radius 1 tangent to its side
    let root = 5.0_f64.sqrt();
    let ax = Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ, Dir::DX)?;
    let frustum = cone(ax, 6.0, 2.0 / root, 12.0 - 4.0 / root)?;
    let tip = sphere(Pnt::new(0.0, 0.0, 12.0 - root), 1.0)?;
    fuse(&frustum, &tip)
}

pub fn build() -> Result<Shape, Refusal> {
    offset_complete_by_arc(&ball_tipped_cone()?, -SHRINK)
}

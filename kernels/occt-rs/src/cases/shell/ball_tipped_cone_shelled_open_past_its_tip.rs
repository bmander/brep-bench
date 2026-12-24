//! A ball-tipped cone shelled to a wall 1.5 thick, open at its base: MakeThickSolid with the base as
//! its closing face. The ball's face, moved inward past its radius, turns inside out and drops out; the
//! moved side is cut at its own apex and meets the base's plane, which the closing face's loops trim to a
//! ring.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_offset::JoinType;
use occt_topo::{Shape, ShapeEnum};

const WALL: f64 = 1.5;

fn ball_tipped_cone() -> Result<Shape, Refusal> {
    let root = 5.0_f64.sqrt();
    let ax = Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ, Dir::DX)?;
    let frustum = cone(ax, 6.0, 2.0 / root, 12.0 - 4.0 / root)?;
    let tip = sphere(Pnt::new(0.0, 0.0, 12.0 - root), 1.0)?;
    let fused = fuse(&frustum, &tip)?;
    // MakeThickSolid closes its result into a solid only when it is given one
    let solids = occt_topo::Explorer::find(&fused, ShapeEnum::Solid);
    if !solids.more() {
        return Err("the fuse gave no solid".into());
    }
    Ok(solids.current().clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let solid = ball_tipped_cone()?;
    let base = face_through(&solid, Pnt::new(1.0, 1.0, 0.0))?;
    thick_solid(&solid, &[base], -WALL, JoinType::Arc)
}

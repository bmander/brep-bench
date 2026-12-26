//! A ring pushed into a block at so steep a lean its inner outline folds.

use crate::helpers::{box_corners, torus};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lean = 65f64.to_radians();
    let ring = torus(
        Ax2::from_pnt_dir(
            Pnt::new(0.0, 0.0, 4.0),
            Dir::new(lean.sin(), 0.0, lean.cos())?,
        ),
        3.0,
        1.0,
    )?;
    let block = box_corners(Pnt::new(-8.0, -8.0, -8.0), Pnt::new(8.0, 8.0, 0.0))?;
    Ok(sweep_cut(
        &block,
        &ring,
        &Motion::slide(Vec3::new(0.0, 0.0, -8.0)),
        0.0,
        1.0,
    )?)
}

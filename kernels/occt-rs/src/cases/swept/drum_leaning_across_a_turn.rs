//! A flat-end mill leaning across a turn, its rims digging past its ends.

use crate::helpers::{cut, cylinder, cylinder_z, translate};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lean = 25f64.to_radians();
    let a = (lean.sin(), 0.0, lean.cos());
    // radius 1, length 3, its middle at (5, 1.2, 0)
    let base = Pnt::new(5.0 - 1.5 * a.0, 1.2, -1.5 * a.2);
    let drum = cylinder(Ax2::from_pnt_dir(base, Dir::new(a.0, a.1, a.2)?), 1.0, 3.0)?;
    let ring = cut(
        &translate(&cylinder_z(8.0, 5.0)?, 0.0, 0.0, -2.5)?,
        &translate(&cylinder_z(3.0, 5.0)?, 0.0, 0.0, -2.5)?,
    )?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &ring,
        &drum,
        &Motion::turn(axis),
        0.0,
        100f64.to_radians(),
    )?)
}

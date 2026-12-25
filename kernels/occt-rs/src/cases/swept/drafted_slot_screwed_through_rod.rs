//! A rod threaded by a drafted bar of slotted section.

use crate::helpers::{cone, cylinder_z, extrude, fuse, polygon_face};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let shrink = 8.0 * 3f64.to_radians().tan();
    let tip_radius = 1.0 - shrink;
    // the two half cones, as whole frusta about the slot's centers (their inner halves lie in
    // the middle block)
    let toward = Dir::new(1.0, 0.0, 0.0)?;
    let side = Dir::new(0.0, 0.0, 1.0)?;
    let a = cone(
        Ax2::new(Pnt::new(4.0, 1.5, 0.0), toward, side)?,
        tip_radius,
        1.0,
        8.0,
    )?;
    let b = cone(
        Ax2::new(Pnt::new(4.0, -1.5, 0.0), toward, side)?,
        tip_radius,
        1.0,
        8.0,
    )?;
    // the middle: |y| ≤ 1.5, its faces in z drafted
    let section = polygon_face(&[
        Pnt::new(4.0, -1.5, -tip_radius),
        Pnt::new(12.0, -1.5, -1.0),
        Pnt::new(12.0, -1.5, 1.0),
        Pnt::new(4.0, -1.5, tip_radius),
    ])?;
    let middle = extrude(section.as_shape(), Vec3::new(0.0, 3.0, 0.0))?;
    let bar = fuse(&fuse(&middle, &a)?, &b)?;
    let rod = cylinder_z(5.0, 20.0)?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &rod,
        &bar,
        &Motion::screw(axis, 6.0),
        (-90f64).to_radians(),
        1350f64.to_radians(),
    )?)
}

//! A sealed helical tunnel in a tilted rod: a box screwed inside it.

use crate::helpers::{box_corners, cylinder_z};
use crate::sweep::moved;
use crate::Refusal;
use occt_gp::{Ax1, Ax3, Dir, Pnt, Trsf, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const LEAD: f64 = 4.0;
const TURNS: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let axis = Dir::new(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0)?;
    let from = Ax3::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X);
    let to = Ax3::new(
        Pnt::new(0.0, 0.0, 0.0),
        axis,
        Dir::new(2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0)?,
    )?;
    let mut placing = Trsf::new();
    placing.set_displacement(&from, &to);
    let rod = moved(&cylinder_z(ROD_RADIUS, ROD_LENGTH)?, &placing)?;
    let box_shape = moved(
        &box_corners(Pnt::new(2.5, -0.5, 2.0), Pnt::new(3.5, 0.5, 3.0))?,
        &placing,
    )?;
    let motion = Motion::screw(Ax1::new(Pnt::new(0.0, 0.0, 0.0), axis), LEAD);
    Ok(sweep_cut(
        &rod,
        &box_shape,
        &motion,
        0.0,
        TURNS * std::f64::consts::TAU,
    )?)
}
